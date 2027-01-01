mod panel;
mod updates;
use crate::{
    audio::{self, Engine, State},
    config::{Config, Wave},
};
use panel::about;
use panel::{ACT, HEIGHT, VIEW, WIDTH};
use std::{
    mem::{size_of, zeroed},
    path::PathBuf,
    ptr::{null, null_mut},
    time::Instant,
};
use updates::Updates;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT,
};
use windows_sys::Win32::{
    Foundation::*,
    Globalization::GetUserDefaultUILanguage,
    Graphics::{Dwm::DwmSetWindowAttribute, Gdi::*},
    System::{LibraryLoader::GetModuleHandleW, ProcessStatus::*, Registry::*, Threading::*},
    UI::{HiDpi::*, Shell::*, WindowsAndMessaging::*},
};
const TRAY: u32 = WM_APP + 1;
const READD: u32 = WM_APP + 2;
const SHOW: u32 = WM_APP + 3;
const POWER: u32 = WM_APP + 4;
const MENU: u32 = WM_APP + 5;
const CLOSE: u32 = WM_APP + 6;
const RESIZED: u32 = WM_APP + 9;
const AUDIO_CHANGED: u32 = WM_APP + 8;
const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
fn wide(v: &str) -> Vec<u16> {
    v.encode_utf16().chain([0]).collect()
}
unsafe fn login() -> bool {
    let mut len = 0;
    RegGetValueW(
        HKEY_CURRENT_USER,
        wide(RUN).as_ptr(),
        wide("FermataRust").as_ptr(),
        RRF_RT_REG_SZ,
        null_mut(),
        null_mut(),
        &mut len,
    ) == 0
}
unsafe fn toggle_login() -> bool {
    let key = wide(RUN);
    let val = wide("FermataRust");
    if login() {
        return RegDeleteKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), val.as_ptr()) == 0;
    }
    let Ok(path) = std::env::current_exe() else {
        return false;
    };
    let Some(s) = path.to_str() else { return false };
    let cmd = wide(&format!("\"{s}\""));
    cmd.len() <= 260
        && RegSetKeyValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            val.as_ptr(),
            REG_SZ,
            cmd.as_ptr().cast(),
            (cmd.len() * 2) as u32,
        ) == 0
}
unsafe fn alert(h: HWND, msg: &str) {
    MessageBoxW(
        h,
        wide(msg).as_ptr(),
        wide("Fermata").as_ptr(),
        MB_ICONINFORMATION,
    );
}
struct App {
    c: Config,
    path: PathBuf,
    state: State,
    engine: Engine,
    tab: usize,
    suspended: bool,
    login: bool,
    sample: (Instant, u64),
    stats: String,
    updates: Updates,
    about: bool,
}
impl App {
    fn status(&self) -> (&str, String) {
        let c = &self.c;
        match &self.state {
            State::Playing(n, rate, _, quiet, _) => (
                if *quiet {
                    c.text("有声，暂缓保活", "Auto-faded")
                } else {
                    c.text("保活中", "Active")
                },
                format!("{n}  ·  {rate} Hz"),
            ),
            State::Starting => (c.text("正在连接", "Connecting"), self.target()),
            State::Paused => (c.text("已暂停", "Paused"), self.target()),
            State::Waiting(_) => (
                c.text("等待设备", "Waiting for output"),
                format!("{}  ·  {} s", self.target(), c.delay()),
            ),
        }
    }
    fn target(&self) -> String {
        if self.c.device.is_empty() {
            self.c.text("系统默认输出", "System default").into()
        } else {
            self.c.name.clone()
        }
    }
    unsafe fn measure(&mut self) {
        let mut mem: PROCESS_MEMORY_COUNTERS = zeroed();
        let h = GetCurrentProcess();
        let (mut c, mut e, mut k, mut u) = (zeroed(), zeroed(), zeroed(), zeroed());
        if K32GetProcessMemoryInfo(h, &mut mem, size_of::<PROCESS_MEMORY_COUNTERS>() as u32) == 0
            || GetProcessTimes(h, &mut c, &mut e, &mut k, &mut u) == 0
        {
            return;
        }
        let t = |f: FILETIME| ((f.dwHighDateTime as u64) << 32) + f.dwLowDateTime as u64;
        let ticks = t(k) + t(u);
        let cpu = if self.sample.1 == 0 {
            "—".into()
        } else {
            format!(
                "{:.2}%",
                ticks.saturating_sub(self.sample.1) as f64
                    / 100000.
                    / self.sample.0.elapsed().as_secs_f64().max(0.001)
            )
        };
        self.sample = (Instant::now(), ticks);
        self.stats = format!(
            "CPU  {cpu}     ·     {:.1} MiB     ·     WASAPI",
            mem.WorkingSetSize as f64 / 1048576.
        );
    }
    fn update(&self) {
        let c = &self.c;
        if self.about {
            VIEW.with_borrow_mut(|v| {
                if v.notice != self.updates.notice {
                    v.focus = 0;
                    v.hover = 0;
                    v.pressed = 0;
                }
                v.about = true;
                v.notice = self.updates.notice;
                if let Some(number) = self.updates.version() {
                    v.detail = format!("v{}  →  v{number}", crate::update::CURRENT);
                }
                v.dark = c.dark;
                v.english = c.english;
                v.auto_update = c.auto_update;
                v.update_label = self.updates.label(c);
                v.rows.clear();
            });
            return;
        }
        let p = c.profile();
        let tr = |z, e| c.text(z, e);
        let fallback = p.adaptive && matches!(self.state, State::Playing(_, _, _, _, true));
        let (title, detail) = self.status();
        let pause = if c.paused {
            tr("继续", "Resume")
        } else {
            tr("暂停", "Pause")
        };
        let mut rows = vec![];
        let mut row = |id, label: &str, value: String| rows.push((id, label.to_string(), value));
        match self.tab {
            0 => {
                row(11, tr("保活信号", "Signal"), String::new());
                row(12, tr("信号电平", "Level"), format!("{} dBFS", p.db));
                if p.wave == Wave::Sine {
                    row(13, tr("正弦频率", "Frequency"), format!("{} Hz", p.hz))
                } else {
                    row(0, tr("频带", "Frequency band"), "30 Hz – 18 kHz".into())
                }
                row(
                    15,
                    tr("有声时自动淡出", "Auto fade"),
                    if fallback {
                        tr("不支持检测，持续保活", "Meter unavailable · continuous")
                    } else {
                        ""
                    }
                    .into(),
                );
            }
            1 => {
                row(20, tr("定时脉冲", "Periodic pulse"), String::new());
                row(21, tr("脉冲间隔", "Interval"), format!("{} s", p.interval));
                row(
                    22,
                    tr("持续时间", "Duration"),
                    format!("{} ms", p.duration_ms),
                );
                row(
                    23,
                    tr("脉冲频率", "Frequency"),
                    format!("{} Hz", p.pulse_hz),
                );
                row(
                    24,
                    tr("峰值电平", "Peak level"),
                    format!("{} dBFS", p.pulse_db),
                );
            }
            2 => {
                row(30, tr("登录时自动启动", "Start at sign-in"), String::new());
                row(31, tr("启动时隐藏窗口", "Start in tray"), String::new());
                row(
                    32,
                    tr("关闭窗口时", "On window close"),
                    if c.quit_on_close {
                        tr("退出应用", "Quit")
                    } else {
                        tr("隐藏到托盘", "Hide in tray")
                    }
                    .into(),
                );
                row(33, tr("深色模式", "Dark mode"), String::new());
                row(
                    34,
                    tr("语言  /  Language", "Language"),
                    tr("简体中文", "English").into(),
                );
            }
            _ => {
                let elapsed = if let State::Playing(_, _, start, _, _) = self.state {
                    let s = start.elapsed().as_secs();
                    format!("{:02}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
                } else {
                    "—".into()
                };
                row(0, tr("连续播放", "Stream uptime"), elapsed);
                row(
                    14,
                    tr("重试间隔", "Retry interval"),
                    format!("{} s", c.delay()),
                );
                row(
                    40,
                    tr("连接详情", "Connection details"),
                    tr("查看详情", "View details").into(),
                );
                row(
                    41,
                    tr("音频服务", "Audio stream"),
                    tr("立即重连", "Reconnect").into(),
                );
                row(
                    42,
                    tr("当前设备配置", "Current profile"),
                    tr("恢复默认", "Reset to defaults").into(),
                );
            }
        }
        VIEW.with_borrow_mut(|v| {
            v.dark = c.dark;
            v.english = c.english;
            v.tab = self.tab;
            v.title = match &self.state {
                State::Playing(n, rate, ..) => {
                    let mode = if c.device.is_empty() && n != "Out: default" {
                        tr("默认 · ", "Default · ")
                    } else {
                        ""
                    };
                    format!("{title}  ·  {mode}{} kHz", *rate as f64 / 1000.)
                }
                State::Waiting(_) => format!("{title}  ·  {} s", c.delay()),
                _ => title.into(),
            };
            v.detail = match &self.state {
                State::Playing(n, ..) if n == "Out: default" && c.device.is_empty() => {
                    tr("系统默认输出", "System default").into()
                }
                State::Playing(n, ..) => n.clone(),
                State::Waiting(_) => self.target(),
                _ => detail,
            };
            v.wave = p.wave.clone() as usize;
            v.db = p.db;
            v.paused = c.paused;
            v.adaptive = p.adaptive;
            v.login = self.login;
            v.pulse = p.pulse;
            v.hidden = c.hidden;
            v.about = false;
            v.notice = None;
            v.fallback = fallback;
            v.active = matches!(self.state, State::Playing(..));
            v.pause = pause.into();
            v.rows = rows;
            if self.tab == 3 {
                v.stats.clone_from(&self.stats);
            }
        });
    }
    unsafe fn act(&mut self, h: HWND, id: usize) -> bool {
        let c = &mut self.c;
        let p = c.profile();
        let options = |items: &[&str], current: usize| -> Option<usize> {
            let menu = CreatePopupMenu();
            for (i, text) in items.iter().enumerate() {
                AppendMenuW(
                    menu,
                    if i == current { MF_CHECKED } else { 0 },
                    i + 1,
                    wide(&text.replace('&', "&&")).as_ptr(),
                );
            }
            let mut pt = panel::anchor(id);
            let mut r = zeroed();
            GetClientRect(h, &mut r);
            pt.x = pt.x * r.right / WIDTH;
            pt.y = pt.y * r.bottom / HEIGHT;
            ClientToScreen(h, &mut pt);
            let cmd = TrackPopupMenu(
                menu,
                TPM_RETURNCMD | TPM_RIGHTALIGN,
                pt.x,
                pt.y,
                0,
                h,
                null(),
            ) as usize;
            DestroyMenu(menu);
            cmd.checked_sub(1)
        };
        let number = |values: &[i32], current: i32, unit: &str| {
            let labels: Vec<_> = values.iter().map(|n| format!("{n} {unit}")).collect();
            options(
                &labels.iter().map(String::as_str).collect::<Vec<_>>(),
                values
                    .iter()
                    .position(|&n| n == current)
                    .unwrap_or(usize::MAX),
            )
            .map(|i| values[i])
        };
        macro_rules! pick {
            ($v:expr) => {
                match $v {
                    Some(x) => x,
                    None => return true,
                }
            };
        }
        let confirm = |msg: &str| {
            MessageBoxW(
                h,
                wide(msg).as_ptr(),
                wide("Fermata").as_ptr(),
                MB_YESNO | MB_ICONWARNING | MB_DEFBUTTON2,
            ) == IDYES
        };
        match id {
            1..=4 => {
                self.tab = id - 1;
                return true;
            }
            5 => c.paused = !c.paused,
            6 => return false,
            10 => {
                let _com = audio::Com::init().ok();
                let Ok(list) = audio::devices() else {
                    alert(h, c.text("无法读取输出设备", "Cannot list audio devices"));
                    return true;
                };
                let mut labels = vec![c.text("跟随系统默认输出", "System default")];
                labels.extend(list.iter().map(|a| a.1.as_str()));
                let i = pick!(options(
                    &labels,
                    if c.device.is_empty() {
                        0
                    } else {
                        list.iter()
                            .position(|a| a.0 == c.device)
                            .map_or(usize::MAX, |i| i + 1)
                    }
                ));
                if i == 0 {
                    c.device.clear();
                    c.name.clear()
                } else {
                    (c.device, c.name) = list[i - 1].clone()
                }
            }
            51..=53 => {
                let i = id - 51;
                if i == p.wave.clone() as usize {
                    return true;
                }
                if i==2 && !confirm(c.text("正弦波可能产生可听啸声。请先调低音量。继续吗？","A sine wave can produce audible whistling. Lower the volume first. Continue?")){return true}
                c.edit().wave = [Wave::Pink, Wave::White, Wave::Sine][i].clone()
            }
            54 | 55 => {
                let mut levels = panel::LEVELS.into_iter();
                let next = if id == 54 {
                    levels.rfind(|n| *n < p.db)
                } else {
                    levels.find(|n| *n > p.db)
                };
                c.edit().db = pick!(next);
            }
            12 => c.edit().db = pick!(number(&panel::LEVELS, p.db, "dBFS")),
            13 => {
                c.edit().hz = pick!(number(
                    &[30, 60, 90, 440, 1000, 15000, 17000, 18000, 19000, 20000],
                    p.hz as i32,
                    "Hz"
                )) as u32
            }
            15 => c.edit().adaptive = !p.adaptive,
            14 => c.retry = pick!(number(&[3, 5, 10, 30, 60], c.delay() as i32, "s")) as u32,
            20 => {
                if !p.pulse
                    && !confirm(c.text(
                        "定时脉冲可能听得见，请先调低音量。开启吗？",
                        "Pulses may be audible. Lower the volume first. Enable?",
                    ))
                {
                    return true;
                }
                c.edit().pulse = !p.pulse
            }
            21 => {
                c.edit().interval = pick!(number(
                    &[10, 30, 60, 120, 180, 300, 600, 900],
                    p.interval as i32,
                    "s"
                )) as u32
            }
            22 => {
                c.edit().duration_ms = pick!(number(
                    &[50, 100, 200, 350, 500, 1000, 2000, 3000],
                    p.duration_ms as i32,
                    "ms"
                )) as u32
            }
            23 => {
                c.edit().pulse_hz = pick!(number(
                    &[30, 50, 70, 90, 120, 200, 300, 500],
                    p.pulse_hz as i32,
                    "Hz"
                )) as u32
            }
            24 => {
                c.edit().pulse_db = pick!(number(
                    &[-70, -60, -50, -40, -36, -32, -28, -24, -20],
                    p.pulse_db,
                    "dBFS"
                ))
            }
            30 => {
                if !toggle_login() {
                    alert(
                        h,
                        c.text("无法更新登录启动项", "Could not update the sign-in entry"),
                    )
                }
                self.login = login();
                return true;
            }
            31 => c.hidden = !c.hidden,
            32 => {
                c.quit_on_close = pick!(options(
                    &[
                        c.text("隐藏到托盘", "Hide in tray"),
                        c.text("退出应用", "Quit")
                    ],
                    usize::from(c.quit_on_close)
                )) == 1
            }
            33 => {
                c.dark = !c.dark;
                theme(h, c.dark)
            }
            34 => c.english = pick!(options(&["简体中文", "English"], usize::from(c.english))) == 1,
            about::OPEN | about::BACK | about::DISMISS => {
                self.about = id == about::OPEN || self.updates.notice.is_some();
                self.updates.dismiss();
                VIEW.with_borrow_mut(|v| {
                    v.focus = 0;
                    v.pressed = 0;
                });
                if self.about {
                    reveal(h, self);
                }
                return true;
            }
            about::PROJECT | about::RELEASES | about::ISSUES | about::STAR | about::DOWNLOAD => {
                if self.about && IsWindowVisible(h) != 0 {
                    let url = about::link(id).unwrap();
                    if ShellExecuteW(
                        h,
                        wide("open").as_ptr(),
                        wide(url).as_ptr(),
                        null(),
                        null(),
                        SW_SHOWNORMAL,
                    ) as isize
                        <= 32
                    {
                        alert(
                            h,
                            &format!(
                                "{}\n{url}",
                                c.text(
                                    "无法打开浏览器，请手动访问以下地址。",
                                    "Could not open your browser. Visit this address manually."
                                )
                            ),
                        );
                    }
                }
                return true;
            }
            35 => self.updates.toggle(h, c),
            about::ACCEPT => {
                if self.about && IsWindowVisible(h) != 0 {
                    self.updates.accept(h);
                }
                return true;
            }
            36 => {
                self.updates.check(h, c, &self.path, false);
                self.about = true;
                if IsWindowVisible(h) == 0 || IsIconic(h) != 0 {
                    reveal(h, self);
                }
                return true;
            }
            40 => {
                alert(
                    h,
                    &match &self.state {
                        State::Waiting(e) => format!("{}\n{e}", self.target()),
                        _ => self.status().1,
                    },
                );
                return true;
            }
            41 => c.paused = false,
            42 => {
                if !confirm(c.text(
                    "重置当前设备的信号和脉冲设置？",
                    "Reset signal and pulse settings for this output?",
                )) {
                    return true;
                }
                c.profiles.remove(&c.device);
            }
            _ => return true,
        }
        if !(30..=35).contains(&id) {
            self.engine.apply(c, self.suspended);
            self.state = if c.paused {
                State::Paused
            } else {
                State::Starting
            }
        }
        if c.save(&self.path).is_err() {
            alert(
                h,
                c.text(
                    "设置保存失败，更改仅在本次运行中生效。",
                    "Changes could not be saved and apply only to this session.",
                ),
            )
        }
        true
    }
}
unsafe fn theme(h: HWND, dark: bool) {
    let enable = dark as i32;
    DwmSetWindowAttribute(h, 20, (&enable as *const i32).cast(), 4);
}
use std::sync::atomic::{AtomicU32, Ordering};
static RESTART: AtomicU32 = AtomicU32::new(0);
unsafe fn pointer_target(h: HWND, l: isize) -> usize {
    let mut r = zeroed();
    GetClientRect(h, &mut r);
    panel::hit(
        (l as i16 as i32) * WIDTH / r.right.max(1),
        ((l >> 16) as i16 as i32) * HEIGHT / r.bottom.max(1),
    )
}
unsafe extern "system" fn proc(h: HWND, m: u32, w: usize, l: isize) -> isize {
    match m {
        TRAY => {
            match l as u32 {
                WM_LBUTTONUP => {
                    PostMessageW(h, SHOW, 0, 0);
                }
                WM_RBUTTONUP => {
                    PostMessageW(h, MENU, 0, 0);
                }
                _ => (),
            }
            0
        }
        WM_SIZE => {
            PostMessageW(h, RESIZED, 0, 0);
            DefWindowProcW(h, m, w, l)
        }
        WM_PAINT => {
            panel::paint(h);
            0
        }
        WM_ERASEBKGND => 1,
        WM_KEYDOWN => {
            panel::key(h, w);
            0
        }
        0x02A3 => {
            // WM_MOUSELEAVE
            VIEW.with_borrow_mut(|v| {
                panel::invalidate_button(h, v, v.hover);
                panel::invalidate_button(h, v, v.pressed);
                v.hover = 0;
                v.pressed = 0;
            });
            0
        }
        WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_LBUTTONUP => {
            let id = pointer_target(h, l);
            if m == WM_MOUSEMOVE {
                TrackMouseEvent(&mut TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: h,
                    dwHoverTime: 0,
                });
            }
            if m == WM_LBUTTONDOWN {
                VIEW.with_borrow_mut(|v| {
                    panel::invalidate_button(h, v, v.focus);
                    v.pressed = id;
                    v.focus = 0;
                });
            }
            if m == WM_LBUTTONUP && id != 0 && VIEW.with_borrow(|v| v.pressed == id) {
                PostMessageW(h, ACT, id, 0);
            }
            VIEW.with_borrow_mut(|v| {
                if m == WM_LBUTTONUP {
                    panel::invalidate_button(h, v, v.pressed);
                    v.pressed = 0;
                }
                if v.hover != id {
                    panel::invalidate_button(h, v, v.hover);
                    panel::invalidate_button(h, v, id);
                    v.hover = id;
                }
            });
            if id != 0 {
                SetCursor(LoadCursorW(null_mut(), IDC_HAND));
            }
            0
        }
        WM_CLOSE => {
            PostMessageW(h, CLOSE, 0, 0);
            0
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        WM_POWERBROADCAST => {
            if matches!(w, 4 | 7 | 18) {
                PostMessageW(h, POWER, w, 0);
            }
            1
        }
        WM_DPICHANGED => {
            let r = &*(l as *const RECT);
            SetWindowPos(
                h,
                null_mut(),
                r.left,
                r.top,
                r.right - r.left,
                r.bottom - r.top,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            0
        }
        _ if m != 0 && m == RESTART.load(Ordering::Relaxed) => {
            PostMessageW(h, READD, 0, 0);
            0
        }
        _ => DefWindowProcW(h, m, w, l),
    }
}
unsafe fn reveal(h: HWND, app: &mut App) {
    // WM_PAINT may run synchronously inside ShowWindow.
    app.login = login();
    app.update();
    theme(h, app.c.dark);
    ShowWindow(h, SW_RESTORE);
    SetForegroundWindow(h);
}
unsafe fn tray_menu(h: HWND, app: &App) {
    let menu = CreatePopupMenu();
    let c = &app.c;
    let toggle = if c.paused {
        c.text("继续保活", "Resume")
    } else {
        c.text("暂停保活", "Pause")
    };
    for (i, label) in [
        (0, app.status().0),
        (1, c.text("打开 Fermata", "Open Fermata")),
        (5, toggle),
        (41, c.text("立即重连", "Reconnect")),
        (36, app.updates.label(c)),
        (about::OPEN, c.text("关于与更新", "About & updates")),
        (6, c.text("退出应用", "Quit Fermata")),
    ] {
        if i == 6 {
            AppendMenuW(menu, MF_SEPARATOR, 0, null());
        }
        AppendMenuW(
            menu,
            if i == 0 { MF_GRAYED } else { 0 },
            i,
            wide(label).as_ptr(),
        );
    }
    let mut p = zeroed();
    GetCursorPos(&mut p);
    SetForegroundWindow(h);
    let cmd = TrackPopupMenu(
        menu,
        TPM_RETURNCMD | TPM_RIGHTBUTTON,
        p.x,
        p.y,
        0,
        h,
        null(),
    ) as usize;
    DestroyMenu(menu);
    if cmd == 1 {
        PostMessageW(h, SHOW, 0, 0);
    } else if cmd > 0 {
        PostMessageW(h, ACT, cmd, 0);
    }
}
pub fn run() {
    unsafe {
        crate::update::wait_for_previous();
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let name = wide("FermataRust");
        let mutex = CreateMutexW(null(), 0, wide("Local\\FermataRust").as_ptr());
        if mutex.is_null() {
            alert(null_mut(), "Fermata could not initialize.");
            return;
        }
        if GetLastError() == ERROR_ALREADY_EXISTS {
            let existing = FindWindowW(name.as_ptr(), null());
            if !existing.is_null() {
                PostMessageW(existing, SHOW, 0, 0);
            }
            return;
        }
        let path = PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default())
            .join("FermataRust/settings.json");
        let english = GetUserDefaultUILanguage() & 1023 != 4;
        let c = match Config::load(&path, english) {
            Ok(c) => c,
            Err(e) => {
                let msg = if english {
                    "Cannot read settings. Rename the file to reset."
                } else {
                    "无法读取配置。请重命名该文件以重置设置。"
                };
                alert(null_mut(), &format!("{msg}\n{}\n{e}", path.display()));
                return;
            }
        };
        let instance = GetModuleHandleW(null());
        let icon = LoadIconW(instance, 1 as _);
        let wc = WNDCLASSW {
            hInstance: instance,
            lpszClassName: name.as_ptr(),
            lpfnWndProc: Some(proc),
            hIcon: icon,
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            ..zeroed()
        };
        RegisterClassW(&wc);
        let dpi = GetDpiForSystem();
        let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
        let mut rect = RECT {
            left: 0,
            top: 0,
            right: WIDTH * dpi as i32 / 96,
            bottom: HEIGHT * dpi as i32 / 96,
        };
        AdjustWindowRectExForDpi(&mut rect, style, 0, 0, dpi);
        let mut area = RECT {
            left: 0,
            top: 0,
            right: GetSystemMetrics(SM_CXSCREEN),
            bottom: GetSystemMetrics(SM_CYSCREEN),
        };
        SystemParametersInfoW(SPI_GETWORKAREA, 0, (&mut area as *mut RECT).cast(), 0);
        let (aw, ah) = (area.right - area.left, area.bottom - area.top);
        let border_x = rect.right - rect.left - WIDTH * dpi as i32 / 96;
        let border_y = rect.bottom - rect.top - HEIGHT * dpi as i32 / 96;
        let scale = (dpi as f64 / 96.)
            .min((aw - border_x - 12) as f64 / WIDTH as f64)
            .min((ah - border_y - 12) as f64 / HEIGHT as f64);
        let (w, ht) = (
            (WIDTH as f64 * scale) as i32 + border_x,
            (HEIGHT as f64 * scale) as i32 + border_y,
        );
        let h = CreateWindowExW(
            0,
            name.as_ptr(),
            wide("Fermata").as_ptr(),
            style,
            area.left + (aw - w) / 2,
            area.top + (ah - ht) / 2,
            w,
            ht,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        if h.is_null() {
            alert(h, c.text("无法打开窗口", "Could not open window"));
            return;
        }
        RESTART.store(
            RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()),
            Ordering::Relaxed,
        );
        let mut tray = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: h,
            uID: 1,
            uFlags: NIF_ICON | NIF_TIP | NIF_MESSAGE,
            uCallbackMessage: TRAY,
            hIcon: icon,
            ..zeroed()
        };
        let window = h as usize;
        let mut app = App {
            c,
            path,
            state: State::Starting,
            engine: Engine::start(move || {
                PostMessageW(window as HWND, AUDIO_CHANGED, 0, 0);
            }),
            tab: 0,
            suspended: false,
            login: false,
            sample: (Instant::now(), 0),
            stats: String::new(),
            updates: Updates::default(),
            about: false,
        };
        app.engine.apply(&app.c, false);
        let minimized = std::env::args_os().any(|a| a == "--minimized");
        Updates::schedule(h, &app.c);
        let show = std::env::args_os().any(|a| a == "--show");
        if (!app.c.hidden || show) && !minimized {
            reveal(h, &mut app)
        }
        let mut msg = zeroed();
        let mut attached = false;
        let mut prev = String::new();
        let mut measuring = false;
        let mut refresh_tray = true;
        loop {
            if refresh_tray {
                let (title, detail) = app.status();
                let tip = format!("Fermata · {title} · {detail}");
                if !attached || tip != prev {
                    tray.szTip = [0; 128];
                    for (a, b) in tray.szTip[..127].iter_mut().zip(tip.encode_utf16()) {
                        *a = b
                    }
                    attached =
                        Shell_NotifyIconW(if attached { NIM_MODIFY } else { NIM_ADD }, &tray) != 0;
                    if !attached && IsWindowVisible(h) == 0 {
                        reveal(h, &mut app)
                    }
                    if !attached {
                        SetTimer(h, 2, 5000, None);
                    } else {
                        KillTimer(h, 2);
                    }
                    prev = tip;
                }
                refresh_tray = false;
            }
            if GetMessageW(&mut msg, null_mut(), 0, 0) <= 0 {
                break;
            }
            // Apply clicks before hit-testing the next queued mouse event.
            // A posted action would otherwise run after an already queued click.
            if msg.hwnd == h && msg.message == WM_LBUTTONUP {
                let id = pointer_target(h, msg.lParam);
                if id != 0 && VIEW.with_borrow(|v| v.pressed == id) {
                    VIEW.with_borrow_mut(|v| v.pressed = 0);
                    msg.message = ACT;
                    msg.wParam = id;
                    msg.lParam = 0;
                }
            }
            match msg.message {
                SHOW => reveal(h, &mut app),
                MENU => tray_menu(h, &app),
                READD => attached = false,
                CLOSE => {
                    if app.c.quit_on_close || !attached {
                        break;
                    }
                    ShowWindow(h, SW_HIDE);
                    // Keep the selected page in App, discard its strings and hit state.
                    VIEW.with_borrow_mut(|v| *v = panel::View::default());
                    app.stats = String::new();
                }
                POWER => {
                    app.suspended = msg.wParam == 4;
                    app.engine.apply(&app.c, app.suspended)
                }
                ACT => {
                    if !app.act(h, msg.wParam) {
                        break;
                    }
                    VIEW.with_borrow_mut(|v| {
                        if msg.lParam == 0 {
                            v.focus = 0;
                        }
                        if matches!(v.focus, 54 | 55) && matches!(app.c.profile().db, -90 | -40) {
                            v.focus = 12;
                        }
                        v.hover = 0;
                    });
                }
                WM_TIMER if msg.wParam == updates::DAILY => {
                    app.updates.check(h, &mut app.c, &app.path, true);
                }
                WM_TIMER if msg.wParam == updates::POLL => {
                    if !app.updates.finished() {
                        continue;
                    }
                    if app.updates.finish(h) {
                        break;
                    }
                    if let Some(notice) = app.updates.notice {
                        app.about = true;
                        // Respect a user hiding the window while a check runs.
                        if notice == updates::Notice::Failed(crate::update::Error::Restore) {
                            reveal(h, &mut app);
                        }
                    }
                }
                WM_TIMER if msg.wParam == 2 => {
                    refresh_tray = !attached;
                    continue;
                }
                WM_TIMER if msg.wParam == 1 => (),
                AUDIO_CHANGED | RESIZED => (),
                _ => {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                    continue;
                }
            }
            // The worker wakes this loop on state changes. Diagnostics sample only while visible.
            let visible = IsWindowVisible(h) != 0 && IsIconic(h) == 0;
            let diagnostics = visible && !app.about && app.tab == 3;
            let tick = msg.message == WM_TIMER && msg.wParam == 1;
            if diagnostics != measuring {
                measuring = diagnostics;
                if diagnostics {
                    app.sample = (Instant::now(), 0);
                    SetTimer(h, 1, 1000, None);
                    app.measure();
                } else {
                    KillTimer(h, 1);
                }
            } else if tick && diagnostics {
                app.measure();
            }
            let mut changed = false;
            if let Some(state) = app.engine.state.take() {
                changed = true;
                app.state = state;
            }
            if !changed && (msg.message == AUDIO_CHANGED || (tick && !diagnostics)) {
                continue;
            }
            refresh_tray = changed || !tick;
            if visible && (msg.message != SHOW || changed || diagnostics) {
                app.update();
                if tick && !changed {
                    panel::invalidate_stats(h);
                } else {
                    InvalidateRect(h, null(), 0);
                }
            }
        }
        Shell_NotifyIconW(NIM_DELETE, &tray);
        DestroyWindow(h);
        CloseHandle(mutex);
    }
}
