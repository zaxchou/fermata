use super::*;
use crate::update::{self, Error, Outcome};
use std::time::{SystemTime, UNIX_EPOCH};

pub const DAILY: usize = 3;
pub const POLL: usize = 4;

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

#[derive(Default)]
pub struct Updates {
    job: Option<update::Job>,
    automatic: bool,
    downloading: bool,
    failed: bool,
}

impl Updates {
    pub fn label(&self, c: &Config) -> &'static str {
        if self.job.is_some() {
            if self.downloading {
                c.text("正在下载…", "Downloading…")
            } else {
                c.text("正在检查…", "Checking…")
            }
        } else if self.failed {
            c.text("重试更新", "Retry update")
        } else {
            c.text("检查更新", "Check for updates")
        }
    }
    pub unsafe fn schedule(h: HWND, c: &Config) {
        KillTimer(h, DAILY);
        if c.auto_update {
            SetTimer(h, DAILY, update::delay(now(), c.last_update_check), None);
        }
    }
    pub unsafe fn toggle(&mut self, h: HWND, c: &mut Config) {
        c.auto_update = !c.auto_update;
        if !c.auto_update && self.automatic {
            // Discard any in-flight result. Workers never replace the executable.
            self.job = None;
            KillTimer(h, POLL);
        }
        Self::schedule(h, c);
    }
    unsafe fn fail(&mut self, h: HWND, c: &Config, err: Error) {
        self.failed = true;
        if self.automatic && err != Error::Restore {
            return;
        }
        let text = match err {
            Error::Network => c.text(
                "无法连接 GitHub。请检查网络、系统 curl 或稍后重试。",
                "Cannot reach GitHub. Check your network and system curl, or try later.",
            ),
            Error::Invalid => c.text(
                "正式版信息或 Windows x64 更新包不可用。",
                "Stable release details or Windows x64 package unavailable.",
            ),
            Error::Integrity => c.text(
                "文件校验或版本不匹配，已取消更新。",
                "Checksum or version mismatch. Update cancelled.",
            ),
            Error::Unpack => c.text(
                "解压失败。请检查系统 tar 或手动下载。",
                "Extraction failed. Check system tar or download manually.",
            ),
            Error::Install => c.text(
                "安装失败。请检查目录写入权限和旧备份，或手动更新。",
                "Installation failed. Check folder permissions and existing backups, or update manually.",
            ),
            Error::Restore => c.text(
                "无法恢复原文件。请退出后将同目录的 .bak 备份改回原文件名。",
                "Restore failed. Quit and rename the .bak file in the app folder to the original filename.",
            ),
        };
        alert(h, text);
    }
    unsafe fn begin(&mut self, h: HWND, c: &Config, release: Option<update::Release>) {
        self.downloading = release.is_some();
        self.failed = false;
        self.job = update::start(release).ok();
        if self.job.is_none() || SetTimer(h, POLL, 250, None) == 0 {
            self.job = None;
            self.fail(h, c, Error::Network);
        }
    }
    pub unsafe fn check(&mut self, h: HWND, c: &mut Config, path: &std::path::Path, auto: bool) {
        if auto && !c.auto_update {
            return;
        }
        if self.job.is_some() {
            if !auto {
                self.automatic = false;
            }
            return;
        }
        self.automatic = auto;
        if c.auto_update {
            c.last_update_check = now();
            let _ = c.save(path);
            Self::schedule(h, c);
        }
        self.begin(h, c, None);
    }
    pub fn finished(&self) -> bool {
        self.job.as_ref().is_some_and(|job| job.is_finished())
    }
    // Only the UI thread commits updates and exits, never a network worker.
    pub unsafe fn finish(&mut self, h: HWND, c: &Config) -> bool {
        KillTimer(h, POLL);
        let Some(job) = self.job.take() else {
            return false;
        };
        match job.join().unwrap_or(Err(Error::Network)) {
            Err(err) => self.fail(h, c, err),
            Ok(Outcome::Current) => {
                if !self.automatic {
                    alert(
                        h,
                        &format!(
                            "Fermata {}\n{}",
                            update::CURRENT,
                            c.text("已是最新正式版。", "You're up to date.")
                        ),
                    );
                }
            }
            Ok(Outcome::Available(release)) => {
                let prompt = c.text(
                    "下载并安装此正式版？应用将自动重启，设置会保留。",
                    "Download and install this release? Fermata will restart and keep your settings.",
                );
                let msg = format!(
                    "Fermata {} → {}\n\n{prompt}",
                    update::CURRENT,
                    release.number
                );
                if self.automatic
                    || MessageBoxW(
                        h,
                        wide(&msg).as_ptr(),
                        wide("Fermata").as_ptr(),
                        MB_YESNO | MB_ICONQUESTION,
                    ) == IDYES
                {
                    self.begin(h, c, Some(release));
                }
            }
            Ok(Outcome::Ready(release, bytes)) => {
                let hidden = IsWindowVisible(h) == 0 || IsIconic(h) != 0;
                match update::install(&release, &bytes, hidden) {
                    Ok(()) => return true,
                    Err(err) => self.fail(h, c, err),
                }
            }
        }
        false
    }
}
