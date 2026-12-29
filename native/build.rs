use std::{env, path::PathBuf, process::Command};
fn main() {
    if env::var("CARGO_CFG_TARGET_OS").unwrap() != "windows" {
        return;
    }
    println!("cargo:rerun-if-changed=../assets/icon.ico");
    println!("cargo:rerun-if-changed=icon.rc");
    let msvc = env::var("CARGO_CFG_TARGET_ENV").unwrap() == "msvc";
    let path = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join(if msvc {
        "icon.res"
    } else {
        "icon.o"
    });
    let mut cmd = if msvc {
        let mut c = Command::new("rc.exe");
        c.arg("/fo").arg(&path).arg("icon.rc");
        c
    } else {
        let mut c = Command::new(if cfg!(windows) {
            "windres"
        } else {
            "x86_64-w64-mingw32-windres"
        });
        c.arg("icon.rc").arg(&path);
        c
    };
    assert!(cmd.status().unwrap().success());
    println!("cargo:rustc-link-arg={}", path.display());
}
