// All audio COM objects live on the worker, including their final Release.
use crate::{
    config::{Config, Profile},
    generator::{Gate, Generator},
};
use std::{
    sync::mpsc::{self, Receiver, RecvTimeoutError, Sender},
    time::{Duration, Instant},
};
use windows::{
    core::{PCWSTR, PWSTR},
    Win32::{
        Devices::FunctionDiscovery::PKEY_Device_FriendlyName,
        Media::Audio::*,
        System::Com::{StructuredStorage::PropVariantToStringAlloc, *},
    },
};

pub enum State {
    Paused,
    Starting,
    Playing(String, u32, Instant, bool, bool),
    Waiting(String),
}
pub struct Engine {
    tx: Sender<Request>,
    pub rx: Receiver<State>,
}
struct Request {
    device: String,
    profile: Profile,
    paused: bool,
    delay: u32,
}
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
pub struct Com;
impl Com {
    pub fn init() -> windows::core::Result<Self> {
        unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).ok()? };
        Ok(Self)
    }
}
impl Drop for Com {
    fn drop(&mut self) {
        unsafe { CoUninitialize() }
    }
}
fn enumerator() -> windows::core::Result<IMMDeviceEnumerator> {
    unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }
}
// Both IMMDevice::GetId and PropVariantToStringAlloc return caller-owned memory.
unsafe fn take(p: PWSTR) -> String {
    let s = p.to_string().unwrap_or_default();
    CoTaskMemFree(Some(p.0.cast()));
    s
}
fn name(d: &IMMDevice) -> windows::core::Result<String> {
    unsafe {
        let v = d
            .OpenPropertyStore(STGM_READ)?
            .GetValue(&PKEY_Device_FriendlyName)?;
        Ok(take(PropVariantToStringAlloc(&v)?))
    }
}
fn id(d: &IMMDevice) -> windows::core::Result<String> {
    unsafe { Ok(format!("wasapi:{}", take(d.GetId()?))) }
}
pub fn devices() -> windows::core::Result<Vec<(String, String)>> {
    unsafe {
        let list = enumerator()?.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
        let mut out = vec![];
        for i in 0..list.GetCount()? {
            if let Ok(d) = list.Item(i) {
                if let (Ok(k), Ok(n)) = (id(&d), name(&d)) {
                    out.push((k, n))
                }
            }
        }
        Ok(out)
    }
}
fn endpoint(key: &str) -> windows::core::Result<IMMDevice> {
    unsafe {
        let e = enumerator()?;
        if key.is_empty() {
            e.GetDefaultAudioEndpoint(eRender, eConsole)
        } else {
            let raw: Vec<u16> = key
                .split_once(':')
                .map_or(key, |(_, v)| v)
                .encode_utf16()
                .chain([0])
                .collect();
            e.GetDevice(PCWSTR(raw.as_ptr()))
        }
    }
}
struct Output {
    client: IAudioClient,
    render: IAudioRenderClient,
    generator: Generator,
    meter: Option<Endpoints::IAudioMeterInformation>,
    gate: Gate,
    capacity: u32,
    ch: usize,
    rate: u32,
    key: String,
    label: String,
    check: Instant,
    last_write: Instant,
    wait: Duration,
}
impl Drop for Output {
    fn drop(&mut self) {
        unsafe {
            let _ = self.client.Stop();
        }
    }
}
impl Output {
    fn open(req: &Request) -> Result<Self> {
        unsafe {
            let d = endpoint(&req.device)?;
            let client: IAudioClient = d.Activate(CLSCTX_ALL, None)?;
            let mix = client.GetMixFormat()?;
            let rate = (*mix).nSamplesPerSec;
            let channels = (*mix).nChannels.clamp(1, 2);
            CoTaskMemFree(Some(mix.cast()));
            let generator = Generator::new(rate, &req.profile)?;
            // Shared-mode PCM conversion lets the audio engine handle surround outputs.
            let fmt = WAVEFORMATEX {
                wFormatTag: 3,
                nChannels: channels,
                nSamplesPerSec: rate,
                nAvgBytesPerSec: rate * channels as u32 * 4,
                nBlockAlign: channels * 4,
                wBitsPerSample: 32,
                cbSize: 0,
            };
            client.Initialize(
                AUDCLNT_SHAREMODE_SHARED,
                AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM,
                3_000_000,
                0,
                &fmt,
                None,
            )?;
            let capacity = client.GetBufferSize()?;
            if capacity == 0 || capacity > rate * 4 {
                return Err("Invalid endpoint buffer".into());
            }
            let mut s = Self {
                render: client.GetService()?,
                generator,
                meter: if req.profile.adaptive {
                    d.Activate(CLSCTX_ALL, None).ok()
                } else {
                    None
                },
                gate: Gate::new(&req.profile, rate),
                capacity,
                ch: channels as usize,
                rate,
                key: id(&d)?,
                label: name(&d).unwrap_or_else(|_| "WASAPI".into()),
                check: Instant::now(),
                last_write: Instant::now(),
                wait: Duration::from_millis(
                    (capacity as u64 * 1000 / rate as u64 / 3).clamp(1, 100),
                ),
                client,
            };
            s.fill()?;
            s.client.Start()?;
            Ok(s)
        }
    }
    fn fill(&mut self) -> Result<()> {
        unsafe {
            let free = self
                .capacity
                .saturating_sub(self.client.GetCurrentPadding()?);
            if free == 0 {
                return if self.last_write.elapsed() > Duration::from_secs(3) {
                    Err("Stream stalled".into())
                } else {
                    Ok(())
                };
            }
            if let Some(m) = &self.meter {
                match m.GetPeakValue() {
                    Ok(peak) => self.gate.observe(peak, Instant::now()),
                    Err(_) => {
                        self.meter = None;
                        self.gate.quiet = false;
                    }
                }
            }
            let data = self.render.GetBuffer(free)?;
            // The stream format above guarantees interleaved 32-bit float samples.
            let out = std::slice::from_raw_parts_mut(data.cast::<f32>(), free as usize * self.ch);
            for frame in out.chunks_exact_mut(self.ch) {
                let sample = self.generator.next();
                frame.fill(if self.meter.is_some() {
                    self.gate.apply(sample)
                } else {
                    sample
                })
            }
            self.render.ReleaseBuffer(free, 0)?;
            self.last_write = Instant::now();
            Ok(())
        }
    }
}
impl Engine {
    pub fn start() -> Self {
        let (tx, cmd) = mpsc::channel::<Request>();
        let (send, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let _com = match Com::init() {
                Ok(v) => v,
                Err(e) => {
                    let _ = send.send(State::Waiting(e.to_string()));
                    return;
                }
            };
            let Ok(mut req) = cmd.recv() else { return };
            'restart: loop {
                while let Ok(r) = cmd.try_recv() {
                    req = r
                }
                if req.paused {
                    let _ = send.send(State::Paused);
                    match cmd.recv() {
                        Ok(r) => req = r,
                        Err(_) => break,
                    }
                    continue;
                }
                let _ = send.send(State::Starting);
                let result = (|| -> Result<Option<Request>> {
                    let mut s = Output::open(&req)?;
                    let since = Instant::now();
                    let _ = send.send(State::Playing(
                        s.label.clone(),
                        s.rate,
                        since,
                        s.gate.quiet,
                        req.profile.adaptive && s.meter.is_none(),
                    ));
                    loop {
                        match cmd.recv_timeout(s.wait) {
                            Ok(r) => return Ok(Some(r)),
                            Err(RecvTimeoutError::Disconnected) => return Ok(None),
                            Err(RecvTimeoutError::Timeout) => (),
                        }
                        let before = (s.gate.quiet, s.meter.is_some());
                        s.fill()?;
                        if (s.gate.quiet, s.meter.is_some()) != before {
                            let _ = send.send(State::Playing(
                                s.label.clone(),
                                s.rate,
                                since,
                                s.gate.quiet,
                                req.profile.adaptive && s.meter.is_none(),
                            ));
                        }
                        if req.device.is_empty() && s.check.elapsed() >= Duration::from_secs(3) {
                            s.check = Instant::now();
                            if id(&endpoint("")?)? != s.key {
                                return Ok(Some(Request {
                                    device: String::new(),
                                    profile: req.profile.clone(),
                                    paused: false,
                                    delay: req.delay,
                                }));
                            }
                        }
                    }
                })();
                match result {
                    Ok(Some(r)) => req = r,
                    Ok(None) => break,
                    Err(e) => {
                        let _ = send.send(State::Waiting(e.to_string()));
                        match cmd.recv_timeout(Duration::from_secs(req.delay as u64)) {
                            Ok(r) => req = r,
                            Err(RecvTimeoutError::Disconnected) => break 'restart,
                            Err(RecvTimeoutError::Timeout) => (),
                        }
                    }
                }
            }
        });
        Self { tx, rx }
    }
    pub fn apply(&self, c: &Config, suspended: bool) {
        let _ = self.tx.send(Request {
            device: c.device.clone(),
            profile: c.profile(),
            paused: c.paused || suspended,
            delay: c.delay(),
        });
    }
}
