use super::*;
use std::cell::RefCell;
use windows_sys::Win32::{Graphics::Gdi::*, UI::Input::KeyboardAndMouse::GetKeyState};
pub const WIDTH: i32 = 832;
pub const HEIGHT: i32 = 584;
pub const ACT: u32 = WM_APP + 7;
pub const LEVELS: [i32; 10] = [-90, -80, -75, -70, -65, -60, -55, -50, -45, -40];
#[derive(Default)]
pub struct View {
    pub dark: bool,
    pub english: bool,
    pub tab: usize,
    pub title: String,
    pub detail: String,
    pub pause: String,
    pub active: bool,
    pub paused: bool,
    pub signal: String,
    pub wave: usize,
    pub db: i32,
    pub adaptive: bool,
    pub fallback: bool,
    pub pulse: bool,
    pub login: bool,
    pub hidden: bool,
    pub rows: Vec<(usize, String, String)>,
    pub stats: String,
    pub focus: usize,
    pub hover: usize,
    pub pressed: usize,
}
thread_local! {pub static VIEW:RefCell<View>=RefCell::default();}
fn buttons(v: &View) -> Vec<(usize, i32, i32, i32, i32)> {
    let mut items: Vec<_> = (0..4)
        .map(|i| (i + 1, 14, 102 + i as i32 * 52, 168, 44))
        .collect();
    items.push((5, 248, 145, 112, 37));
    for (i, (id, _, _)) in v.rows.iter().enumerate() {
        let y = 268 + 58 * i as i32;
        match *id {
            0 => (),
            11 => {
                for k in 0..3 {
                    items.push((51 + k, 479 + 100 * k as i32, y + 10, 100, 38));
                }
            }
            12 => {
                if v.db > LEVELS[0] {
                    items.push((54, 601, y + 12, 34, 34));
                }
                items.push((12, 635, y + 12, 110, 34));
                if v.db < LEVELS[9] {
                    items.push((55, 745, y + 12, 34, 34));
                }
            }
            _ => items.push((*id, 224, y, 580, 58)),
        }
    }
    items.push((6, 14, 523, 168, 42));
    items
}
pub unsafe fn invalidate(h: HWND, x: i32, y: i32, w: i32, ht: i32) {
    let mut r = zeroed();
    GetClientRect(h, &mut r);
    let dirty = RECT {
        left: x * r.right / WIDTH,
        top: y * r.bottom / HEIGHT,
        right: (x + w) * r.right / WIDTH + 1,
        bottom: (y + ht) * r.bottom / HEIGHT + 1,
    };
    InvalidateRect(h, &dirty, 0);
}
pub unsafe fn invalidate_button(h: HWND, v: &View, id: usize) {
    if let Some((_, x, y, w, ht)) = buttons(v).into_iter().find(|b| b.0 == id) {
        invalidate(h, x - 2, y - 2, w + 4, ht + 4);
    }
}
pub fn hit(x: i32, y: i32) -> usize {
    VIEW.with_borrow(|v| {
        buttons(v)
            .into_iter()
            .find(|&(_, a, b, w, h)| x >= a && y >= b && x < a + w && y < b + h)
            .map_or(0, |p| p.0)
    })
}
pub unsafe fn key(h: HWND, k: usize) {
    if k == 27 {
        PostMessageW(h, WM_CLOSE, 0, 0);
        return;
    }
    VIEW.with_borrow_mut(|v| {
        let items = buttons(v);
        match k {
            9 | 37..=40 => {
                let back = k == 37 || k == 38 || (k == 9 && GetKeyState(16) < 0);
                let ix = items.iter().position(|a| a.0 == v.focus);
                let n = items.len();
                v.focus = items[match ix {
                    Some(i) => (if back { i + n - 1 } else { i + 1 }) % n,
                    None => {
                        if back {
                            n - 1
                        } else {
                            0
                        }
                    }
                }]
                .0;
                InvalidateRect(h, null(), 0);
            }
            13 | 32 if v.focus != 0 => {
                PostMessageW(h, ACT, v.focus, 1);
            }
            _ => (),
        }
    });
}
pub fn anchor(action: usize) -> POINT {
    VIEW.with_borrow(|v| {
        buttons(v).into_iter().find(|b| b.0 == action).map_or(
            POINT { x: 32, y: 100 },
            |(_, x, y, w, h)| POINT {
                x: x + w - 8,
                y: y + h - 4,
            },
        )
    })
}
struct Canvas {
    dc: HDC,
    english: bool,
}
fn rgb(c: u32) -> u32 {
    (c & 255) << 16 | c & 0xff00 | c >> 16
}
impl Canvas {
    unsafe fn rect(&self, x: i32, y: i32, w: i32, h: i32, r: i32, color: u32) {
        let b = CreateSolidBrush(rgb(color));
        let prev = SelectObject(self.dc, b);
        let pen = SelectObject(self.dc, GetStockObject(NULL_PEN));
        RoundRect(self.dc, x, y, x + w + 1, y + h + 1, r * 2, r * 2);
        SelectObject(self.dc, pen);
        SelectObject(self.dc, prev);
        DeleteObject(b);
    }
    #[allow(clippy::too_many_arguments)]
    unsafe fn text(
        &self,
        t: &str,
        x: i32,
        y: i32,
        w: i32,
        size: i32,
        bold: bool,
        color: u32,
        align: u32,
    ) {
        let family = if self.english {
            "Segoe UI"
        } else {
            "Microsoft YaHei UI"
        };
        let make_font = |family: &str| {
            CreateFontW(
                -size,
                0,
                0,
                0,
                if bold { 600 } else { 400 },
                0,
                0,
                0,
                DEFAULT_CHARSET as u32,
                0,
                0,
                ANTIALIASED_QUALITY as u32,
                0,
                wide(family).as_ptr(),
            )
        };
        let mut font = make_font(family);
        let old = SelectObject(self.dc, font);
        if !self.english {
            let mut glyph = 0u16;
            GetGlyphIndicesW(self.dc, wide("中").as_ptr(), 1, &mut glyph, 1);
            if glyph == 0xffff || glyph == 0 {
                let fallback = make_font("Noto Sans CJK SC");
                SelectObject(self.dc, fallback);
                DeleteObject(font);
                font = fallback;
            }
        }
        SetTextColor(self.dc, rgb(color));
        let mut rect = RECT {
            left: x,
            top: y - 18,
            right: x + w,
            bottom: y + 18,
        };
        DrawTextW(
            self.dc,
            wide(t).as_ptr(),
            -1,
            &mut rect,
            align | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS | DT_NOPREFIX,
        );
        SelectObject(self.dc, old);
        DeleteObject(font);
    }
    unsafe fn line(&self, points: &[(i32, i32)], width: i32, color: u32) {
        let p = CreatePen(PS_SOLID, width, rgb(color));
        let old = SelectObject(self.dc, p);
        let path: Vec<_> = points.iter().map(|&(x, y)| POINT { x, y }).collect();
        Polyline(self.dc, path.as_ptr(), path.len() as i32);
        SelectObject(self.dc, old);
        DeleteObject(p);
    }
    unsafe fn icon(&self, id: usize, x: i32, y: i32, color: u32) {
        let line = |a: &[(i32, i32)]| {
            let pts: Vec<_> = a.iter().map(|&(i, j)| (i + x, j + y)).collect();
            self.line(&pts, 2, color);
        };
        match id {
            1 => {
                for (i, n) in [3, 6, 10, 5, 2].iter().enumerate() {
                    self.rect(x - 9 + 4 * i as i32, y - n, 2, n * 2, 1, color)
                }
            }
            2 => line(&[(-10, 0), (-5, 0), (-2, -9), (2, 8), (5, 0), (10, 0)]),
            3 => {
                for (k, dx) in [-4, 4, -3].iter().enumerate() {
                    let y = y - 7 + k as i32 * 7;
                    self.rect(x - 9, y - 1, 18, 2, 1, color);
                    self.rect(x + dx - 3, y - 3, 6, 6, 3, color);
                }
            }
            4 => {
                line(&[(-9, -8), (-9, 8), (10, 8)]);
                line(&[(-5, 2), (-1, -3), (3, 0), (9, -7)]);
            }
            6 => {
                line(&[(0, -8), (-8, -8), (-8, 8), (0, 8)]);
                line(&[(-2, 0), (10, 0)]);
                line(&[(5, -5), (10, 0), (5, 5)]);
            }
            _ => (),
        }
    }
    unsafe fn draw(&self, v: &View, bounds: RECT) {
        let (bg, rail, fg, sub, accent, tint, rule, hover, soft, switch) = if v.dark {
            (
                0x18191d, 0x121317, 0xf8f6f1, 0xb4b4be, 0xff9470, 0x3d2b28, 0x303238, 0x272830,
                0x232429, 0x595d69,
            )
        } else {
            (
                0xffffff, 0xf7f6f3, 0x25242b, 0x686972, 0xc14421, 0xffe9df, 0xe9e8e6, 0xf8f7f5,
                0xf3f2ef, 0xb2b4bf,
            )
        };
        let tr = |a, b| if v.english { b } else { a };
        let hot = |id| v.hover == id || v.pressed == id;
        self.rect(0, 0, WIDTH, HEIGHT, 0, bg);
        self.rect(0, 0, 195, HEIGHT, 0, rail);
        self.line(&[(195, 0), (195, HEIGHT)], 1, rule);
        let nav = [
            tr("音频", "Audio"),
            tr("定时脉冲", "Pulse"),
            tr("偏好设置", "Preferences"),
            tr("诊断", "Diagnostics"),
        ];
        if bounds.left < 196 && bounds.top < 307 {
            self.rect(24, 29, 38, 38, 12, 0xed6038);
            let pen = CreatePen(PS_SOLID, 3, rgb(0xffffff));
            let old = SelectObject(self.dc, pen);
            Arc(self.dc, 31, 38, 55, 62, 55, 50, 31, 50);
            SelectObject(self.dc, old);
            DeleteObject(pen);
            self.rect(40, 47, 6, 6, 3, 0xffffff);
            self.text("Fermata", 73, 48, 116, 23, true, fg, 0);
            for (i, label) in nav.iter().enumerate() {
                let y = 124 + 52 * i as i32;
                let sel = v.tab == i;
                let ink = if sel {
                    accent
                } else {
                    if hot(i + 1) {
                        fg
                    } else {
                        sub
                    }
                };
                if sel || hot(i + 1) {
                    self.rect(14, y - 22, 168, 44, 11, if sel { tint } else { rule });
                }
                self.icon(i + 1, 39, y, ink);
                self.text(label, 63, y, 114, 15, sel, ink, 0);
            }
        }
        if bounds.left < 196 && bounds.bottom > 410 {
            self.text("WASAPI", 27, 434, 100, 12, true, sub, 0);
            self.text(
                env!("CARGO_PKG_VERSION"),
                108,
                434,
                60,
                12,
                false,
                sub,
                DT_RIGHT,
            );
            let mut stats = v.stats.split('·');
            let cpu = stats
                .next()
                .unwrap_or_default()
                .trim()
                .trim_start_matches("CPU")
                .trim();
            let memory = stats.next().unwrap_or_default().trim();
            for (i, (label, value)) in [("CPU", cpu), (tr("内存", "Memory"), memory)]
                .iter()
                .enumerate()
            {
                let y = 464 + i as i32 * 25;
                self.text(label, 27, y, 66, 13, false, sub, 0);
                self.text(value, 88, y, 80, 13, false, fg, DT_RIGHT);
            }
            self.rect(24, 511, 146, 1, 0, rule);
            if hot(6) {
                self.rect(14, 523, 168, 42, 10, tint)
            }
            self.icon(6, 39, 544, if hot(6) { accent } else { sub });
            self.text(
                tr("退出应用", "Quit app"),
                63,
                544,
                115,
                14,
                false,
                if hot(6) { accent } else { sub },
                0,
            );
        }
        if bounds.right > 222 && bounds.top < 210 {
            landscape::draw(self.dc, v.dark);
            self.rect(249, 48, 8, 8, 4, if v.active { 0x8ff5c6 } else { 0xffcf89 });
            self.text(&v.title, 266, 52, 345, 14, true, 0xfff7ea, 0);
            self.text(&v.detail, 247, 86, 302, 26, true, 0xffffff, 0);
            self.text(&v.signal, 249, 118, 365, 14, false, 0xffeee7, 0);
            self.rect(
                248,
                145,
                112,
                37,
                19,
                if hot(5) { 0xffdbc8 } else { 0xfffaf3 },
            );
            if v.paused {
                for i in 0..10 {
                    self.rect(270 + i, 157 + i / 2, 1, 13 - i, 0, 0x392738);
                }
            } else {
                for x in [270, 276] {
                    self.rect(x, 158, 3, 11, 1, 0x392738);
                }
            }
            self.text(&v.pause, 284, 163, 66, 14, true, 0x392738, DT_CENTER);
        }
        if bounds.right > 222 && bounds.bottom > 213 {
            let title = [tr("音频设置", "Audio settings"), nav[1], nav[2], nav[3]][v.tab];
            self.text(title, 225, 237, 349, 20, true, fg, 0);
            if v.tab == 1 {
                self.text(
                    tr("仅在常规信号无效时开启", "Only enable if needed"),
                    530,
                    238,
                    272,
                    13,
                    false,
                    sub,
                    DT_RIGHT,
                );
            }
            if v.tab == 3 {
                self.text("WASAPI", 536, 238, 267, 13, true, sub, DT_RIGHT);
            }
            self.rect(224, 266, 580, 292, 16, rule);
            self.rect(225, 267, 578, 290, 15, bg);
            for (i, (id, label, value)) in v.rows.iter().enumerate() {
                let id = *id;
                let y = 297 + 58 * i as i32;
                if i > 0 {
                    self.line(&[(247, y - 29), (779, y - 29)], 1, rule)
                }
                if id != 0 && hot(id) && id != 12 {
                    self.rect(228, y - 27, 572, 53, 11, hover)
                }
                let fallback = id == 15 && v.fallback;
                self.text(
                    label,
                    248,
                    y - if fallback { 9 } else { 0 },
                    206,
                    15,
                    false,
                    fg,
                    0,
                );
                if fallback {
                    self.text(value, 248, y + 11, 395, 12, false, sub, 0)
                }
                match id {
                    0 => self.text(value, 463, y, 315, 15, false, sub, DT_RIGHT),
                    11 => {
                        self.rect(479, y - 19, 300, 38, 10, soft);
                        for (i, text) in [
                            tr("粉红噪声", "Pink"),
                            tr("白噪声", "White"),
                            tr("正弦波", "Sine"),
                        ]
                        .iter()
                        .enumerate()
                        {
                            let x = 479 + 100 * i as i32;
                            if i == v.wave {
                                self.rect(x + 2, y - 16, 96, 33, 8, rule);
                                self.rect(x + 3, y - 16, 94, 32, 8, if v.dark { tint } else { bg });
                            } else if hot(i + 51) {
                                self.rect(x + 3, y - 16, 94, 32, 8, rule)
                            }
                            self.text(
                                text,
                                x,
                                y,
                                100,
                                14,
                                i == v.wave,
                                if i == v.wave { accent } else { sub },
                                DT_CENTER,
                            );
                        }
                    }
                    12 => {
                        for (id, x, enabled) in
                            [(54, 601, v.db > LEVELS[0]), (55, 745, v.db < LEVELS[9])]
                        {
                            self.rect(x, y - 17, 34, 34, 9, if hot(id) { tint } else { soft });
                            let col = if !enabled {
                                switch
                            } else if hot(id) {
                                accent
                            } else {
                                fg
                            };
                            self.rect(x + 11, y - 1, 12, 2, 1, col);
                            if id == 55 {
                                self.rect(x + 16, y - 6, 2, 12, 1, col)
                            }
                        }
                        self.text(
                            value,
                            635,
                            y,
                            110,
                            15,
                            true,
                            if hot(12) { accent } else { fg },
                            DT_CENTER,
                        );
                    }
                    15 | 20 | 30 | 31 | 33 => {
                        let checked = match id {
                            15 => v.adaptive,
                            20 => v.pulse,
                            30 => v.login,
                            31 => v.hidden,
                            _ => v.dark,
                        };
                        if id == 15 && !fallback {
                            self.text(value, 491, y, 229, 14, false, sub, DT_RIGHT)
                        }
                        self.rect(
                            737,
                            y - 12,
                            42,
                            24,
                            12,
                            if checked { 0xe65c33 } else { switch },
                        );
                        self.rect(if checked { 758 } else { 740 }, y - 9, 18, 18, 9, 0xffffff);
                    }
                    40..=42 => {
                        self.rect(622, y - 17, 157, 34, 9, if hot(id) { tint } else { soft });
                        self.text(
                            value,
                            622,
                            y,
                            157,
                            14,
                            true,
                            if id == 42 || hot(id) { accent } else { fg },
                            DT_CENTER,
                        );
                    }
                    _ => {
                        self.text(
                            value,
                            455,
                            y,
                            299,
                            15,
                            false,
                            if hot(id) { accent } else { fg },
                            DT_RIGHT,
                        );
                        self.line(&[(767, y - 2), (772, y + 3), (777, y - 2)], 2, sub);
                    }
                }
            }
        }
        for (id, x, y, w, h) in buttons(v) {
            if v.focus == id {
                let p = CreatePen(PS_SOLID, 2, rgb(accent));
                let old = SelectObject(self.dc, p);
                let brush = SelectObject(self.dc, GetStockObject(NULL_BRUSH));
                RoundRect(self.dc, x + 2, y + 2, x + w - 2, y + h - 2, 14, 14);
                SelectObject(self.dc, brush);
                SelectObject(self.dc, old);
                DeleteObject(p);
            }
        }
    }
}
// Supersample at low DPI to keep the small line icons and type smooth.
pub unsafe fn paint(h: HWND) {
    let mut ps = zeroed();
    let dest = BeginPaint(h, &mut ps);
    let mut r = zeroed();
    GetClientRect(h, &mut r);
    if r.right > 0 && r.bottom > 0 {
        let dc = CreateCompatibleDC(dest);
        let dirty = ps.rcPaint;
        let (w, ht) = (dirty.right - dirty.left, dirty.bottom - dirty.top);
        if w <= 0 || ht <= 0 {
            DeleteDC(dc);
            EndPaint(h, &ps);
            return;
        }
        let bounds = RECT {
            left: dirty.left * WIDTH / r.right,
            top: dirty.top * HEIGHT / r.bottom,
            right: dirty.right * WIDTH / r.right,
            bottom: dirty.bottom * HEIGHT / r.bottom,
        };
        let scale = if r.right < WIDTH * 2 { 2 } else { 1 };
        let (sw, sh) = (w * scale, ht * scale);
        let mut bits = null_mut();
        let mut info: BITMAPINFO = zeroed();
        info.bmiHeader = BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: sw,
            biHeight: -sh,
            biPlanes: 1,
            biBitCount: 32,
            ..zeroed()
        };
        let bmp = CreateDIBSection(dest, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        if !bmp.is_null() && !dc.is_null() {
            let old = SelectObject(dc, bmp);
            SetBkMode(dc, TRANSPARENT as i32);
            SetMapMode(dc, MM_ANISOTROPIC);
            SetWindowExtEx(dc, WIDTH, HEIGHT, null_mut());
            SetViewportExtEx(dc, r.right * scale, r.bottom * scale, null_mut());
            SetViewportOrgEx(dc, -dirty.left * scale, -dirty.top * scale, null_mut());
            VIEW.with_borrow(|v| {
                Canvas {
                    dc,
                    english: v.english,
                }
                .draw(v, bounds)
            });
            GdiFlush();
            if scale == 2 {
                let px = std::slice::from_raw_parts_mut(bits.cast::<u32>(), (sw * sh) as usize);
                let w = w as usize;
                for i in 0..ht as usize {
                    for j in 0..w {
                        let k = i * w * 4 + 2 * j;
                        let (a, b, c, d) = (px[k], px[k + 1], px[k + w * 2], px[k + w * 2 + 1]);
                        let avg = |mask| ((a & mask) + (b & mask) + (c & mask) + (d & mask)) >> 2;
                        px[i * w + j] =
                            (avg(0xff00ffu32) & 0xff00ffu32) | (avg(0xff00u32) & 0xff00u32);
                    }
                }
                info.bmiHeader.biWidth = w as i32;
                info.bmiHeader.biHeight = -ht;
            }
            SetDIBitsToDevice(
                dest,
                dirty.left,
                dirty.top,
                w as u32,
                ht as u32,
                0,
                0,
                0,
                ht as u32,
                bits,
                &info,
                DIB_RGB_COLORS,
            );
            SelectObject(dc, old);
        }
        DeleteObject(bmp);
        DeleteDC(dc);
    }
    EndPaint(h, &ps);
}
