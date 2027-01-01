//! The About page is drawn in the existing window. Opening it is entirely local.
use super::*;

pub const OPEN: usize = 37;
pub const BACK: usize = 38;
pub const PROJECT: usize = 60;
pub const RELEASES: usize = 61;
pub const ISSUES: usize = 62;
pub const STAR: usize = 63;
const CHECK: Button = (36, 248, 70, 144, 34);
const AUTO: Button = (35, LEFT, 122, RIGHT - LEFT, 46);
const LINKS: [Button; 3] = [
    (PROJECT, LEFT, 178, RIGHT - LEFT, 40),
    (RELEASES, LEFT, 218, RIGHT - LEFT, 40),
    (ISSUES, LEFT, 258, RIGHT - LEFT, 40),
];
pub(super) const BUTTONS: [Button; 7] = [
    (BACK, 14, 8, 36, 36),
    CHECK,
    AUTO,
    LINKS[0],
    LINKS[1],
    LINKS[2],
    (STAR, 232, 309, 176, 36),
];

pub fn link(action: usize) -> Option<&'static str> {
    // GitHub handles sign-in and the actual Star action on the repository page.
    match action {
        PROJECT | STAR => Some(env!("CARGO_PKG_REPOSITORY")),
        RELEASES => Some(concat!(env!("CARGO_PKG_REPOSITORY"), "/releases")),
        ISSUES => Some(concat!(env!("CARGO_PKG_REPOSITORY"), "/issues")),
        _ => None,
    }
}

impl Canvas {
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
            tr("关于与更新", "About & updates"),
            58,
            26,
            320,
            17,
            true,
            p.fg,
            0,
        );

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
        assert_eq!(link(36), None);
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
