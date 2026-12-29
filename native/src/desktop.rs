use cpal::{traits::*, Device, SampleFormat, Stream};
use serde_json::json;
use std::{
    fs,
    mem::zeroed,
    path::PathBuf,
    ptr::{null, null_mut},
    sync::{
        atomic::{AtomicU32, Ordering},
        Arc,
    },
};
use windows_sys::Win32::{
    Foundation::*,
    System::{LibraryLoader::GetModuleHandleW, Threading::CreateMutexW},
    UI::{Shell::*, WindowsAndMessaging::*},
};

const TRAY: u32 = WM_APP + 1;
const LEVELS: [i32; 6] = [-90, -80, -70, -60, -50, -40];
fn wide(v: &str) -> Vec<u16> {
    v.encode_utf16().chain([0]).collect()
}
fn path() -> PathBuf {
    PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join("FermataRust/settings.json")
}
struct App {
    target: String,
    label: String,
    db: i32,
    white: bool,
    paused: bool,
    stream: Option<Stream>,
    active: String,
    status: String,
    ticks: Arc<AtomicU32>,
    last: u32,
}
fn devices() -> Vec<(String, String, Device)> {
    cpal::default_host()
        .output_devices()
        .into_iter()
        .flatten()
        .filter_map(|d| {
            Some((
                d.id().ok()?.to_string(),
                d.description().ok()?.name().to_owned(),
                d,
            ))
        })
        .collect()
}
impl App {
    fn load() -> Self {
        let v = serde_json::from_slice::<serde_json::Value>(&fs::read(path()).unwrap_or_default())
            .unwrap_or_default();
        Self {
            target: v["device"].as_str().unwrap_or_default().into(),
            label: v["name"].as_str().unwrap_or_default().into(),
            db: LEVELS
                .into_iter()
                .find(|&n| Some(n as i64) == v["db"].as_i64())
                .unwrap_or(-60),
            white: v["white"] == true,
            paused: v["paused"] == true,
            stream: None,
            active: String::new(),
            status: String::new(),
            ticks: Arc::default(),
            last: 0,
        }
    }
    fn save(&self) -> std::io::Result<()> {
        let p = path();
        fs::create_dir_all(p.parent().unwrap())?;
        let tmp = p.with_extension("tmp");
        fs::write(&tmp,json!({"device":self.target,"name":self.label,"db":self.db,"white":self.white,"paused":self.paused}).to_string())?;
        fs::rename(tmp, p)
    }
    fn refresh(&mut self) {
        if self.paused {
            self.stream = None;
            self.status = "已暂停".into();
            return;
        }
        // A healthy pinned stream needs no endpoint enumeration.
        let tick = self.ticks.load(Ordering::Relaxed);
        let healthy = self.stream.is_some() && tick != self.last && tick != 0;
        if healthy && !self.target.is_empty() {
            self.last = tick;
            return;
        }
        let current = if self.target.is_empty() {
            cpal::default_host().default_output_device().and_then(|d| {
                Some((
                    d.id().ok()?.to_string(),
                    d.description().ok()?.name().to_string(),
                    d,
                ))
            })
        } else {
            devices().into_iter().find(|d| d.0 == self.target)
        };
        let Some((id, name, d)) = current else {
            self.stream = None;
            self.status = format!(
                "等待连接 · {}",
                if self.target.is_empty() {
                    "默认设备"
                } else {
                    &self.label
                }
            );
            return;
        };
        if healthy && self.active == id {
            self.last = tick;
            return;
        }
        self.stream = None;
        self.last = 0;
        self.ticks = Arc::default();
        self.status = match self.open(d) {
            Ok((s, rate)) => {
                self.stream = Some(s);
                self.active = id;
                format!("保活中 · {name} · {rate} Hz")
            }
            Err(e) => format!("等待重试 · {e}"),
        };
    }
    fn open(&self, d: Device) -> Result<(Stream, u32), Box<dyn std::error::Error>> {
        let format = d.default_output_config()?;
        let config = format.config();
        let ch = config.channels as usize;
        let rate = config.sample_rate;
        if ch == 0 || rate < 8000 {
            return Err("无效的音频格式".into());
        }
        let samples = super::signal::noise(rate, self.db, self.white);
        let mut pos = 0;
        let ticks = self.ticks.clone();
        let errors = ticks.clone();
        macro_rules! build {
            ($t:ty) => {
                d.build_output_stream(
                    &config,
                    move |out: &mut [$t], _| {
                        for frame in out.chunks_mut(ch) {
                            frame.fill(<$t as cpal::FromSample<f32>>::from_sample_(samples[pos]));
                            pos = (pos + 1) % samples.len();
                        }
                        ticks.fetch_add(1, Ordering::Relaxed);
                    },
                    move |_| errors.store(0, Ordering::Relaxed),
                    None,
                )?
            };
        }
        let s = match format.sample_format() {
            SampleFormat::F32 => build!(f32),
            SampleFormat::I16 => build!(i16),
            SampleFormat::I32 => build!(i32),
            _ => return Err("不支持的音频格式".into()),
        };
        s.play()?;
        Ok((s, rate))
    }
    unsafe fn menu(&mut self, h: HWND) -> bool {
        let menu = CreatePopupMenu();
        let outputs = CreatePopupMenu();
        let list = devices();
        item(outputs, 100, "跟随系统默认输出", self.target.is_empty());
        for (i, (id, name, _)) in list.iter().enumerate() {
            item(outputs, 101 + i, name, *id == self.target);
        }
        item(menu, 0, &self.status, false);
        item(
            menu,
            1,
            if self.paused {
                "继续保活"
            } else {
                "暂停保活"
            },
            false,
        );
        AppendMenuW(menu, MF_SEPARATOR, 0, null());
        AppendMenuW(menu, MF_POPUP, outputs as usize, wide("输出设备").as_ptr());
        item(menu, 2, "粉红噪声", !self.white);
        item(menu, 3, "白噪声", self.white);
        let levels = CreatePopupMenu();
        for (i, n) in LEVELS.iter().enumerate() {
            item(levels, 10 + i, &format!("{n} dBFS"), *n == self.db)
        }
        AppendMenuW(
            menu,
            MF_POPUP,
            levels as usize,
            wide(&format!("电平    {} dBFS", self.db)).as_ptr(),
        );
        AppendMenuW(menu, MF_SEPARATOR, 0, null());
        item(menu, 4, "立即重连", false);
        item(menu, 5, "退出 Fermata", false);
        let mut p = zeroed();
        GetCursorPos(&mut p);
        SetForegroundWindow(h);
        let id = TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_RIGHTBUTTON,
            p.x,
            p.y,
            0,
            h,
            null(),
        ) as usize;
        PostMessageW(h, WM_NULL, 0, 0);
        DestroyMenu(menu);
        match id {
            1 => self.paused = !self.paused,
            2 | 3 => self.white = id == 3,
            4 => self.paused = false,
            5 => return false,
            10..=15 => self.db = LEVELS[id - 10],
            100 => {
                self.target.clear();
                self.label.clear()
            }
            101.. => {
                if let Some((id, name, _)) = list.get(id - 101) {
                    self.target = id.clone();
                    self.label = name.clone()
                }
            }
            _ => return true,
        }
        self.stream = None;
        self.refresh();
        if self.save().is_err() {
            alert("无法保存设置，本次更改仅在当前运行期间生效。")
        }
        true
    }
}
unsafe fn item(m: HMENU, id: usize, label: &str, checked: bool) {
    let flags = if id == 0 {
        MF_GRAYED
    } else if checked {
        MF_CHECKED
    } else {
        0
    };
    AppendMenuW(m, flags, id, wide(&label.replace('&', "&&")).as_ptr());
}
unsafe fn alert(msg: &str) {
    MessageBoxW(
        null_mut(),
        wide(msg).as_ptr(),
        wide("Fermata").as_ptr(),
        MB_ICONINFORMATION,
    );
}
unsafe extern "system" fn proc(h: HWND, msg: u32, w: usize, l: isize) -> isize {
    if msg == TRAY {
        if matches!(l as u32, WM_LBUTTONUP | WM_RBUTTONUP) {
            PostMessageW(h, WM_APP + 2, 0, 0);
        }
        return 0;
    }
    if msg == WM_DESTROY {
        PostQuitMessage(0);
        return 0;
    }
    DefWindowProcW(h, msg, w, l)
}
pub fn run() {
    unsafe {
        let mutex = CreateMutexW(null(), 0, wide("Local\\FermataRust").as_ptr());
        if !mutex.is_null() && GetLastError() == ERROR_ALREADY_EXISTS {
            alert("Fermata 已在系统托盘运行。");
            return;
        }
        let instance = GetModuleHandleW(null());
        let name = wide("FermataRust");
        let wc = WNDCLASSW {
            hInstance: instance,
            lpszClassName: name.as_ptr(),
            lpfnWndProc: Some(proc),
            ..zeroed()
        };
        RegisterClassW(&wc);
        let h = CreateWindowExW(
            0,
            name.as_ptr(),
            name.as_ptr(),
            0,
            0,
            0,
            0,
            0,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        if h.is_null() {
            alert("无法创建托盘窗口。");
            return;
        }
        let mut icon = NOTIFYICONDATAW {
            cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: h,
            uID: 1,
            uFlags: NIF_ICON | NIF_TIP | NIF_MESSAGE,
            uCallbackMessage: TRAY,
            hIcon: LoadIconW(instance, 1 as _),
            ..zeroed()
        };
        let restart = RegisterWindowMessageW(wide("TaskbarCreated").as_ptr());
        let mut app = App::load();
        app.refresh();
        let mut action = NIM_ADD;
        SetTimer(h, 1, 10000, None);
        let mut msg = zeroed();
        let mut previous = String::new();
        loop {
            if action == NIM_ADD || previous != app.status {
                previous.clone_from(&app.status);
                icon.szTip = [0; 128];
                for (a, b) in icon.szTip[..127]
                    .iter_mut()
                    .zip(format!("Fermata · {}", app.status).encode_utf16())
                {
                    *a = b
                }
                if Shell_NotifyIconW(action, &icon) == 0 && action == NIM_ADD {
                    alert("无法添加系统托盘图标。");
                    break;
                }
            }
            if GetMessageW(&mut msg, null_mut(), 0, 0) <= 0 {
                break;
            }
            action = NIM_MODIFY;
            match msg.message {
                WM_TIMER => app.refresh(),
                m if m == restart => action = NIM_ADD,
                m if m == WM_APP + 2 => {
                    if !app.menu(h) {
                        break;
                    }
                }
                _ => {
                    DispatchMessageW(&msg);
                }
            }
        }
        Shell_NotifyIconW(NIM_DELETE, &icon);
        DestroyWindow(h);
    }
}
