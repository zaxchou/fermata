#![cfg_attr(windows, windows_subsystem = "windows")]
#[cfg(windows)]
mod audio;
#[cfg(any(windows, test))]
mod config;
#[cfg(windows)]
mod desktop;
#[cfg(any(windows, test))]
mod generator;
#[cfg(any(windows, test))]
mod latest;
#[cfg(any(windows, test))]
mod update;
#[cfg(windows)]
fn main() {
    desktop::run()
}
#[cfg(not(windows))]
fn main() {
    eprintln!("Fermata requires Windows");
}

#[cfg(any(windows, test))]
mod signal;
