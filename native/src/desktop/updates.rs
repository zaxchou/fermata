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

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Notice {
    Current,
    Available,
    Failed(Error),
}

#[derive(Default)]
pub struct Updates {
    job: Option<update::Job>,
    pub notice: Option<Notice>,
    pending: Option<update::Release>,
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
    fn fail(&mut self, err: Error) {
        self.failed = true;
        if !self.automatic || err == Error::Restore {
            self.notice = Some(Notice::Failed(err));
        }
    }
    pub fn dismiss(&mut self) {
        self.notice = None;
        self.pending = None;
    }
    pub fn version(&self) -> Option<&str> {
        self.pending.as_ref().map(|r| r.number.as_str())
    }
    pub unsafe fn accept(&mut self, h: HWND) {
        if let Some(release) = self.pending.take() {
            self.notice = None;
            self.begin(h, Some(release));
        }
    }
    unsafe fn begin(&mut self, h: HWND, release: Option<update::Release>) {
        self.downloading = release.is_some();
        self.failed = false;
        self.job = update::start(release).ok();
        if self.job.is_none() || SetTimer(h, POLL, 250, None) == 0 {
            self.job = None;
            self.fail(Error::Network);
        }
    }
    pub unsafe fn check(&mut self, h: HWND, c: &mut Config, path: &std::path::Path, auto: bool) {
        if auto {
            // Don't overwrite a visible result or a critical recovery message.
            // A day-old notice hidden in the tray must not block daily checks.
            let visible = IsWindowVisible(h) != 0 && IsIconic(h) == 0;
            if !c.auto_update
                || self.notice == Some(Notice::Failed(Error::Restore))
                || (visible && self.notice.is_some())
            {
                return;
            }
        }
        if self.job.is_some() {
            if !auto {
                self.automatic = false;
            }
            return;
        }
        self.dismiss();
        self.automatic = auto;
        if c.auto_update {
            c.last_update_check = now();
            let _ = c.save(path);
            Self::schedule(h, c);
        }
        self.begin(h, None);
    }
    pub fn finished(&self) -> bool {
        self.job.as_ref().is_some_and(|job| job.is_finished())
    }
    // Only the UI thread commits updates and exits, never a network worker.
    pub unsafe fn finish(&mut self, h: HWND) -> bool {
        KillTimer(h, POLL);
        let Some(job) = self.job.take() else {
            return false;
        };
        match job.join().unwrap_or(Err(Error::Network)) {
            Err(err) => self.fail(err),
            Ok(Outcome::Current) => {
                if !self.automatic {
                    self.notice = Some(Notice::Current);
                }
            }
            Ok(Outcome::Available(release)) => {
                if self.automatic {
                    self.begin(h, Some(release));
                } else {
                    self.pending = Some(release);
                    self.notice = Some(Notice::Available);
                }
            }
            Ok(Outcome::Ready(release, bytes)) => {
                let hidden = IsWindowVisible(h) == 0 || IsIconic(h) != 0;
                match update::install(&release, &bytes, hidden) {
                    Ok(()) => return true,
                    Err(err) => self.fail(err),
                }
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn background_errors_stay_quiet_except_failed_rollback() {
        let mut updates = Updates {
            automatic: true,
            ..Default::default()
        };
        updates.fail(Error::Unpack);
        assert!(updates.failed);
        assert_eq!(updates.notice, None);
        updates.fail(Error::Restore);
        assert_eq!(updates.notice, Some(Notice::Failed(Error::Restore)));
        updates.dismiss();
        assert_eq!(updates.notice, None);
        updates.automatic = false;
        updates.fail(Error::Unpack);
        assert_eq!(updates.notice, Some(Notice::Failed(Error::Unpack)));
    }
}
