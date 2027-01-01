#![cfg(windows)]
use std::{
    fs,
    process::{Child, Command},
    ptr::null,
    thread::sleep,
    time::{Duration, Instant},
};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

struct Process(Child);
impl Drop for Process {
    fn drop(&mut self) {
        if let Ok(None) = self.0.try_wait() {
            let _ = self.0.kill();
        }
        let _ = self.0.wait();
    }
}
#[track_caller]
fn until(mut check: impl FnMut() -> bool) {
    let start = Instant::now();
    while !check() {
        assert!(start.elapsed() < Duration::from_secs(10), "GUI timeout");
        sleep(Duration::from_millis(100))
    }
}

#[test]
#[ignore = "requires an interactive Windows session without a running Fermata instance"]
fn tray_and_settings() {
    let path = std::env::temp_dir().join(format!("fermata-gui-{}", std::process::id()));
    let dir = path.join("FermataRust");
    fs::create_dir_all(&dir).unwrap();
    let settings = dir.join("settings.json");
    fs::write(&settings, br#"{"paused":true,"white":true,"db":-70}"#).unwrap();
    let class: Vec<_> = "FermataRust".encode_utf16().chain([0]).collect();
    unsafe {
        assert!(
            FindWindowW(class.as_ptr(), null()).is_null(),
            "Close Fermata before running"
        );
        let exe = std::env::var_os("FERMATA_TEST_BIN")
            .unwrap_or_else(|| env!("CARGO_BIN_EXE_fermata").into());
        let mut app = Process(Command::new(&exe).env("APPDATA", &path).spawn().unwrap());
        let mut h = std::ptr::null_mut();
        until(|| {
            h = FindWindowW(class.as_ptr(), null());
            !h.is_null() && IsWindowVisible(h) != 0
        });
        let mut pid = 0;
        GetWindowThreadProcessId(h, &mut pid);
        assert_eq!(pid, app.0.id());
        let post = |m, w, l| assert_ne!(PostMessageW(h, m, w, l), 0);
        post(WM_APP + 7, 3, 0); // Preferences
        post(WM_APP + 7, 33, 0); // Toggle dark mode and persist legacy settings
        until(|| {
            fs::read_to_string(&settings)
                .unwrap_or_default()
                .contains("\"dark\": true")
        });
        let saved: serde_json::Value =
            serde_json::from_slice(&fs::read(&settings).unwrap()).unwrap();
        assert_eq!(saved["profiles"][""]["db"], -70);
        assert_eq!(saved["profiles"][""]["wave"], "White");
        assert_eq!(saved["paused"], true);
        // Click using the actual client dimensions, including DPI scaling.
        let mut rect = std::mem::zeroed();
        assert_ne!(GetClientRect(h, &mut rect), 0);
        let click = |x: i32, y: i32| {
            let pos = ((x * rect.right / 424) | ((y * rect.bottom / 358) << 16)) as isize;
            post(WM_LBUTTONDOWN, 1, pos);
            post(WM_LBUTTONUP, 0, pos);
        };
        let profile = || {
            serde_json::from_slice::<serde_json::Value>(&fs::read(&settings).unwrap()).unwrap()
                ["profiles"][""]
                .clone()
        };
        // Legacy users stay offline until they enable updates explicitly.
        assert_eq!(saved["auto_update"], false);
        click(96, 333); // Settings → About & updates
        for enabled in [true, false] {
            click(368, 145);
            until(|| {
                let config: serde_json::Value =
                    serde_json::from_slice(&fs::read(&settings).unwrap()).unwrap();
                config["auto_update"] == enabled && config["last_update_check"] == 0
            });
        }
        click(31, 26); // Return to Settings.
        click(65, 90);
        click(199, 144);
        click(250, 200);
        until(|| {
            let p = profile();
            p["wave"] == "Pink" && p["db"] == -75
        });
        // Focus the minus button, then activate it twice without retabbing.
        for _ in 0..10 {
            post(WM_KEYDOWN, 9, 0);
        }
        post(WM_KEYDOWN, 13, 0);
        until(|| profile()["db"] == -80);
        post(WM_KEYDOWN, 13, 0);
        until(|| profile()["db"] == -90);
        click(250, 200);
        click(375, 200);
        until(|| profile()["db"] == -80);
        // Rapid tab changes must route each click to the new layout.
        click(373, 312);
        until(|| profile()["adaptive"] == true);
        click(353, 86);
        click(260, 86);
        click(375, 253);
        until(|| {
            fs::read_to_string(&settings)
                .unwrap_or_default()
                .contains("\"dark\": false")
        });
        click(65, 86);
        click(373, 312);
        until(|| profile()["adaptive"] == false);
        post(WM_CLOSE, 0, 0);
        until(|| IsWindowVisible(h) == 0);
        post(WM_APP + 1, 0, WM_LBUTTONUP as isize);
        until(|| IsWindowVisible(h) != 0);
        post(WM_KEYDOWN, 27, 0);
        until(|| IsWindowVisible(h) == 0);
        let mut second = Process(Command::new(&exe).env("APPDATA", &path).spawn().unwrap());
        until(|| second.0.try_wait().unwrap().is_some());
        until(|| IsWindowVisible(h) != 0);
        post(WM_APP + 7, 6, 0);
        until(|| app.0.try_wait().unwrap().is_some());
        assert!(app.0.wait().unwrap().success());
    }
    fs::remove_file(settings).unwrap();
    fs::remove_dir(dir).unwrap();
    fs::remove_dir(path).unwrap();
}
