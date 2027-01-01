//! The About page is drawn in the existing window. Opening it is entirely local.
use super::*;
use crate::update::Error;
use updates::Notice;

pub const OPEN: usize = 37;
pub const BACK: usize = 38;
pub const PROJECT: usize = 60;
pub const RELEASES: usize = 61;
pub const ISSUES: usize = 62;
pub const STAR: usize = 63;
pub const DOWNLOAD: usize = 64;
pub const ACCEPT: usize = 65;
pub const DISMISS: usize = 66;
const CHECK: Button = (36, 248, 70, 144, 34);
const AUTO: Button = (35, LEFT, 122, RIGHT - LEFT, 46);
const LINKS: [Button; 3] = [
    (PROJECT, LEFT, 178, RIGHT - LEFT, 40),
    (RELEASES, LEFT, 218, RIGHT - LEFT, 40),
    (ISSUES, LEFT, 258, RIGHT - LEFT, 40),
];
const BUTTONS: [Button; 7] = [
    (BACK, 14, 8, 36, 36),
    CHECK,
    AUTO,
    LINKS[0],
    LINKS[1],
    LINKS[2],
    (STAR, 232, 309, 176, 36),
];

const fn pair(left: usize, right: usize) -> [Button; 3] {
    [
        BUTTONS[0],
        (left, 38, 276, 168, 40),
        (right, 218, 276, 168, 40),
    ]
}
const RETRY: [Button; 3] = pair(DOWNLOAD, CHECK.0);
const CONFIRM: [Button; 3] = pair(DISMISS, ACCEPT);
const DONE: [Button; 2] = [BUTTONS[0], (DISMISS, 128, 276, 168, 40)];

pub(super) fn targets(v: &View) -> &'static [Button] {
    if !v.about {
        return &[];
    }
    match v.notice {
        None => &BUTTONS,
        Some(Notice::Current | Notice::Failed(Error::Restore)) => &DONE,
        Some(Notice::Available) => &CONFIRM,
        Some(Notice::Failed(_)) => &RETRY,
    }
}

pub fn link(action: usize) -> Option<&'static str> {
    // GitHub handles sign-in and the actual Star action on the repository page.
    match action {
        PROJECT | STAR => Some(env!("CARGO_PKG_REPOSITORY")),
        DOWNLOAD => Some(concat!(env!("CARGO_PKG_REPOSITORY"), "/releases/latest")),
        RELEASES => Some(concat!(env!("CARGO_PKG_REPOSITORY"), "/releases")),
        ISSUES => Some(concat!(env!("CARGO_PKG_REPOSITORY"), "/issues")),
        _ => None,
    }
}

impl Canvas {
    unsafe fn draw_notice(&self, v: &View, p: &Palette, notice: Notice) {
        let tr = |zh, en| if v.english { en } else { zh };
        let (title, first, second) = match notice {
            Notice::Available => (
                tr("发现新版本", "Update available"),
                v.detail.as_str(),
                tr(
                    "更新后会自动重启，保留你的设置。",
                    "Fermata will restart and keep your settings.",
                ),
            ),
            Notice::Current => (
                tr("已是最新版本", "You're up to date"),
                tr(
                    "你正在使用最新的 Fermata 正式版。",
                    "You have the latest stable release of Fermata.",
                ),
                "",
            ),
            Notice::Failed(Error::Unpack) => (
                tr("无法解压更新包", "Couldn’t unpack the update"),
                tr(
                    "未能从更新包中读取 Fermata.exe。",
                    "Couldn’t read Fermata.exe from the ZIP file.",
                ),
                tr(
                    "当前版本未改动，可以继续使用。",
                    "Your current version is unchanged.",
                ),
            ),
            Notice::Failed(Error::Network) => (
                tr("无法连接 GitHub", "Can’t reach GitHub"),
                tr(
                    "请检查网络连接后重试。",
                    "Check your connection and try again.",
                ),
                tr(
                    "也可以从 GitHub 手动下载。",
                    "You can also download from GitHub.",
                ),
            ),
            Notice::Failed(Error::Invalid) => (
                tr("更新包暂不可用", "Update unavailable"),
                tr(
                    "未找到可用的 Windows x64 正式版。",
                    "No valid Windows x64 release was found.",
                ),
                tr(
                    "请稍后重试，或查看发布页。",
                    "Try again later or check GitHub Releases.",
                ),
            ),
            Notice::Failed(Error::Integrity) => (
                tr("更新未通过校验", "Verification failed"),
                tr(
                    "文件校验值或版本号不匹配。",
                    "The file or version could not be verified.",
                ),
                tr(
                    "已停止安装，当前版本未改动。",
                    "Installation stopped. No changes were made.",
                ),
            ),
            Notice::Failed(Error::Install) => (
                tr("无法安装更新", "Couldn’t install the update"),
                tr(
                    "请确认程序目录可写，并检查同名备份。",
                    "Check folder permissions and existing backups.",
                ),
                tr(
                    "当前版本仍可使用。",
                    "You can keep using the current version.",
                ),
            ),
            Notice::Failed(Error::Restore) => (
                tr("需要手动恢复", "Restore the backup"),
                tr(
                    "请退出 Fermata，打开程序目录。",
                    "Quit Fermata and open its folder.",
                ),
                tr(
                    "将 .bak 备份改回原来的程序文件名。",
                    "Rename the .bak file to the original EXE name.",
                ),
            ),
        };
        self.text(
            concat!("Fermata  v", env!("CARGO_PKG_VERSION")),
            250,
            26,
            145,
            13,
            false,
            p.sub,
            DT_RIGHT,
        );
        self.rect(184, 82, 56, 56, 16, p.tint);
        match notice {
            Notice::Available => {
                self.line(&[(212, 96), (212, 115)], 3, p.accent);
                self.line(&[(203, 107), (212, 116), (221, 107)], 3, p.accent);
                self.line(
                    &[(199, 116), (199, 122), (225, 122), (225, 116)],
                    2,
                    p.accent,
                );
            }
            Notice::Current => self.line(&[(199, 110), (208, 119), (225, 101)], 3, p.accent),
            Notice::Failed(_) => {
                self.rect(197, 95, 30, 30, 15, p.accent);
                self.rect(199, 97, 26, 26, 13, p.tint);
                self.rect(210, 101, 4, 12, 2, p.accent);
                self.rect(210, 115, 4, 4, 2, p.accent);
            }
        }
        self.text(title, 28, 168, 368, 20, true, p.fg, DT_CENTER);
        self.text(
            first,
            28,
            if second.is_empty() { 216 } else { 205 },
            368,
            14,
            false,
            p.sub,
            DT_CENTER,
        );
        self.text(second, 28, 228, 368, 14, false, p.sub, DT_CENTER);

        let actions = &targets(v)[1..];
        for &(id, x, y, w, h) in actions {
            let hot = v.hover == id || v.pressed == id;
            let primary = id == actions.last().unwrap().0;
            let label = match id {
                ACCEPT => tr("下载并重启", "Install & restart"),
                DOWNLOAD => tr("手动下载", "GitHub Releases"),
                DISMISS if primary => tr("知道了", "Done"),
                DISMISS => tr("稍后", "Later"),
                _ => tr("重试", "Retry"),
            };
            let (fill, ink) = if primary {
                let active = if v.dark { 0xffb08c } else { 0x9f3412 };
                (if hot { active } else { p.accent }, p.on_accent)
            } else {
                self.rect(x, y, w, h, 9, if hot { p.accent } else { p.rule });
                (
                    if hot { p.tint } else { p.surface },
                    if hot { p.accent } else { p.fg },
                )
            };
            let pad = i32::from(!primary);
            self.rect(x + pad, y + pad, w - 2 * pad, h - 2 * pad, 9 - pad, fill);
            let external = id == DOWNLOAD;
            self.text(
                label,
                x,
                y + h / 2,
                w - if external { 18 } else { 0 },
                14,
                true,
                ink,
                DT_CENTER,
            );
            if external {
                let a = x + if v.english { 139 } else { 113 };
                self.line(&[(a, 300), (a + 9, 291)], 2, ink);
                self.line(&[(a + 1, 291), (a + 9, 291), (a + 9, 299)], 2, ink);
            }
        }
    }

    pub(super) unsafe fn draw_about(&self, v: &View, p: &Palette) {
        let tr = |zh, en| if v.english { en } else { zh };
        let hot = |id| v.hover == id || v.pressed == id;
        let card = |y, h| {
            self.rect(LEFT, y, RIGHT - LEFT, h, 10, p.rule);
            self.rect(LEFT + 1, y + 1, RIGHT - LEFT - 2, h - 2, 9, p.surface);
        };
        if hot(BACK) {
            self.rect(14, 8, 36, 36, 8, p.surface);
        }
        let ink = if hot(BACK) { p.accent } else { p.fg };
        self.line(&[(31, 19), (24, 26), (31, 33)], 2, ink);
        self.line(&[(25, 26), (41, 26)], 2, ink);
        self.text(
            if v.notice.is_some() {
                tr("软件更新", "Software update")
            } else {
                tr("关于与更新", "About & updates")
            },
            58,
            26,
            320,
            17,
            true,
            p.fg,
            0,
        );

        if let Some(notice) = v.notice {
            card(52, 290);
            self.draw_notice(v, p, notice);
            return;
        }
        card(52, 116);
        self.brand(32, 66, p.tint, p.accent);
        self.text("Fermata", 86, 76, 84, 18, true, p.fg, 0);
        self.text(
            concat!("v", env!("CARGO_PKG_VERSION")),
            166,
            77,
            78,
            13,
            false,
            p.sub,
            0,
        );
        self.text("Rust  ·  WASAPI  ·  MIT", 86, 98, 158, 12, false, p.sub, 0);
        let (id, x, y, w, h) = CHECK;
        self.rect(x, y, w, h, 7, if hot(id) { p.accent } else { p.tint });
        self.text(
            v.update_label,
            x,
            y + h / 2,
            w,
            13,
            true,
            if hot(id) { p.on_accent } else { p.accent },
            DT_CENTER,
        );
        self.rect(32, 121, END - 32, 1, 0, p.rule);
        if hot(AUTO.0) {
            self.rect(18, 123, 388, 43, 7, p.hover);
        }
        self.text(
            tr("自动更新", "Auto-update"),
            32,
            145,
            115,
            14,
            false,
            p.fg,
            0,
        );
        self.text(
            tr("每天检查并自动安装", "Check and install daily"),
            147,
            145,
            188,
            12,
            false,
            p.sub,
            DT_RIGHT,
        );
        self.toggle(145, v.auto_update, hot(AUTO.0), p);

        card(178, 120);
        for (i, (id, _, y, _, h)) in LINKS.into_iter().enumerate() {
            let (title, target) = match id {
                PROJECT => (tr("项目主页", "Project"), "zaxchou/fermata"),
                RELEASES => (tr("版本发布", "Releases"), "GitHub Releases"),
                _ => (tr("问题反馈", "Report an issue"), "GitHub Issues"),
            };
            if i > 0 {
                self.rect(32, y, END - 32, 1, 0, p.rule);
            }
            if hot(id) {
                self.rect(18, y + 2, 388, h - 4, 6, p.hover);
            }
            let cy = y + h / 2;
            self.text(title, 32, cy, 164, 14, false, p.fg, 0);
            self.text(target, 198, cy, 168, 13, false, p.accent, DT_RIGHT);
            self.line(&[(380, cy + 5), (390, cy - 5)], 2, p.accent);
            self.line(&[(381, cy - 5), (390, cy - 5), (390, cy + 4)], 2, p.accent);
        }
        self.text(
            tr("喜欢 Fermata？", "Enjoying Fermata?"),
            22,
            327,
            204,
            14,
            false,
            p.fg,
            0,
        );
        let ink = if hot(STAR) { p.on_accent } else { p.accent };
        self.rect(
            232,
            309,
            176,
            36,
            8,
            if hot(STAR) { p.accent } else { p.tint },
        );
        let x = if v.english { 263 } else { 255 };
        self.line(
            &[
                (x, 319),
                (x + 3, 324),
                (x + 8, 325),
                (x + 4, 329),
                (x + 5, 335),
                (x, 332),
                (x - 5, 335),
                (x - 4, 329),
                (x - 8, 325),
                (x - 3, 324),
                (x, 319),
            ],
            2,
            ink,
        );
        self.text(
            tr("去 GitHub 点 Star", "Star on GitHub"),
            267,
            327,
            129,
            13,
            true,
            ink,
            DT_CENTER,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn links_only_open_the_project() {
        let repo = "https://github.com/zaxchou/fermata";
        assert_eq!(link(PROJECT), Some(repo));
        assert_eq!(link(STAR), Some(repo));
        assert_eq!(
            link(RELEASES),
            Some("https://github.com/zaxchou/fermata/releases")
        );
        assert_eq!(
            link(ISSUES),
            Some("https://github.com/zaxchou/fermata/issues")
        );
        assert_eq!(
            link(DOWNLOAD),
            Some("https://github.com/zaxchou/fermata/releases/latest")
        );
        assert_eq!(link(36), None);
    }
    #[test]
    fn notice_replaces_about_controls() {
        let mut view = View {
            about: true,
            ..Default::default()
        };
        for (notice, expected) in [
            (Notice::Failed(Error::Unpack), &RETRY[..]),
            (Notice::Available, &CONFIRM[..]),
            (Notice::Current, &DONE[..]),
            (Notice::Failed(Error::Restore), &DONE[..]),
        ] {
            view.notice = Some(notice);
            assert_eq!(buttons(&view).collect::<Vec<_>>(), expected);
        }
    }
    #[test]
    fn about_replaces_underlying_hit_targets() {
        let view = View {
            about: true,
            tab: 2,
            ..Default::default()
        };
        assert_eq!(buttons(&view).collect::<Vec<_>>(), BUTTONS);
        VIEW.with_borrow_mut(|v| *v = view);
        for (id, x, y, w, h) in BUTTONS {
            assert_eq!(hit(x + w / 2, y + h / 2), id);
        }
        assert_eq!(hit(365, 30), 0);
        VIEW.with_borrow_mut(|v| *v = View::default());
    }
}
