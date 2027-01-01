pub(super) mod about;
use super::*;
use std::cell::RefCell;
use windows_sys::Win32::{Graphics::Gdi::*, UI::Input::KeyboardAndMouse::GetKeyState};
pub const WIDTH: i32 = 424;
pub const HEIGHT: i32 = 358;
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
    pub wave: usize,
    pub db: i32,
    pub adaptive: bool,
    pub fallback: bool,
    pub pulse: bool,
    pub login: bool,
    pub hidden: bool,
    pub about: bool,
    pub notice: Option<updates::Notice>,
    pub auto_update: bool,
    pub update_label: &'static str,
    pub rows: Vec<(usize, String, String)>,
    pub stats: String,
    pub focus: usize,
    pub hover: usize,
    pub pressed: usize,
}
thread_local! {pub static VIEW:RefCell<View>=RefCell::default();}
const LEFT: i32 = 16;
const RIGHT: i32 = WIDTH - LEFT;
const TAB: i32 = (RIGHT - LEFT) / 4;
const TOP: i32 = 116;
const SEGMENT: i32 = 77;
const END: i32 = RIGHT - 16;
const WAVE_X: i32 = END - 3 * SEGMENT;
const LEVEL_X: i32 = END - 158;
fn row_height(tab: usize) -> i32 {
    match tab {
        0 => 56,
        1 => 45,
        _ => 39,
    }
}
type Button = (usize, i32, i32, i32, i32);
fn buttons(v: &View) -> impl Iterator<Item = Button> + '_ {
    let header = [(10, 12, 10, 285, 56), (5, 308, 20, 100, 36)];
    let tabs = (0..4).map(|i| (i + 1, LEFT + TAB * i as i32, 72, TAB, 36));
    let step = row_height(v.tab);
    let rows = v.rows.iter().enumerate().flat_map(move |(i, &(id, _, _))| {
        let y = TOP + step * i as i32;
        let mid = y + step / 2;
        let mut slots = [None; 3];
        match id {
            0 => (),
            11 => {
                for (k, slot) in slots.iter_mut().enumerate() {
                    *slot = Some((51 + k, WAVE_X + SEGMENT * k as i32, mid - 17, SEGMENT, 34));
                }
            }
            12 => {
                slots = [
                    (v.db > LEVELS[0]).then_some((54, LEVEL_X, mid - 16, 32, 32)),
                    Some((12, LEVEL_X + 32, mid - 16, 94, 32)),
                    (v.db < LEVELS[9]).then_some((55, END - 32, mid - 16, 32, 32)),
                ];
            }
            _ => slots[0] = Some((id, LEFT, y, RIGHT - LEFT, step)),
        }
        slots.into_iter().flatten()
    });
    header
        .into_iter()
        .chain(tabs)
        .chain(rows)
        .chain(
            [(about::OPEN, 16, 315, 180, 36), (6, 328, 315, 80, 36)]
                .into_iter()
                .filter(|_| v.tab == 2),
        )
        .filter(|_| !v.about)
        .chain(about::targets(v).iter().copied())
}
pub unsafe fn invalidate_stats(h: HWND) {
    invalidate(h, 204, TOP + 1, END - 204, row_height(3) - 2);
    invalidate(h, LEFT, 316, RIGHT - LEFT, 34);
}
unsafe fn invalidate(h: HWND, x: i32, y: i32, w: i32, ht: i32) {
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
    if let Some((_, x, y, w, ht)) = buttons(v).find(|b| b.0 == id) {
        invalidate(h, x - 2, y - 2, w + 4, ht + 4);
    }
}
pub fn hit(x: i32, y: i32) -> usize {
    VIEW.with_borrow(|v| {
        buttons(v)
            .find(|&(_, a, b, w, h)| x >= a && y >= b && x < a + w && y < b + h)
            .map_or(0, |p| p.0)
    })
}
pub unsafe fn key(h: HWND, k: usize) {
    if k == 27 {
        if VIEW.with_borrow(|v| v.about) {
            PostMessageW(h, ACT, about::BACK, 0);
        } else {
            PostMessageW(h, WM_CLOSE, 0, 0);
        }
        return;
    }
    VIEW.with_borrow_mut(|v| match k {
        9 | 37..=40 => {
            let back = k == 37 || k == 38 || (k == 9 && GetKeyState(16) < 0);
            let ix = buttons(v).position(|a| a.0 == v.focus);
            let n = buttons(v).count();
            let index = match ix {
                Some(i) => (if back { i + n - 1 } else { i + 1 }) % n,
                None => {
                    if back {
                        n - 1
                    } else {
                        0
                    }
                }
            };
            let next = buttons(v).nth(index).map_or(0, |b| b.0);
            invalidate_button(h, v, v.focus);
            v.focus = next;
            invalidate_button(h, v, v.focus);
        }
        13 | 32 if v.focus != 0 => {
            PostMessageW(h, ACT, v.focus, 1);
        }
        _ => (),
    });
}
pub fn anchor(action: usize) -> POINT {
    VIEW.with_borrow(|v| {
        buttons(v)
            .find(|b| b.0 == action)
            .map_or(POINT { x: 32, y: 100 }, |(_, x, y, w, h)| POINT {
                x: x + w - 8,
                y: y + h - 4,
            })
    })
}
struct Palette {
    on_accent: u32,
    surface: u32,
    fg: u32,
    sub: u32,
    accent: u32,
    tint: u32,
    rule: u32,
    hover: u32,
    switch: u32,
}
struct Canvas {
    dc: HDC,
    english: bool,
    // Per-paint handles only. No GDI objects survive a paint or DPI change.
    fonts: RefCell<Vec<(i32, bool, HFONT)>>,
}
impl Drop for Canvas {
    fn drop(&mut self) {
        for &(_, _, font) in self.fonts.get_mut().iter() {
            unsafe {
                DeleteObject(font);
            }
        }
    }
}
fn rgb(c: u32) -> u32 {
    (c & 255) << 16 | c & 0xff00 | c >> 16
}
impl Canvas {
    unsafe fn rect(&self, x: i32, y: i32, w: i32, h: i32, r: i32, color: u32) {
        let prev = SelectObject(self.dc, GetStockObject(DC_BRUSH));
        SetDCBrushColor(self.dc, rgb(color));
        let pen = SelectObject(self.dc, GetStockObject(NULL_PEN));
        RoundRect(self.dc, x, y, x + w + 1, y + h + 1, r * 2, r * 2);
        SelectObject(self.dc, pen);
        SelectObject(self.dc, prev);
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
        let mut fonts = self.fonts.borrow_mut();
        let old =
            if let Some(&(_, _, font)) = fonts.iter().find(|&&(n, b, _)| n == size && b == bold) {
                SelectObject(self.dc, font)
            } else {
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
                if !font.is_null() {
                    fonts.push((size, bold, font));
                }
                old
            };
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
    }
    unsafe fn line<const N: usize>(&self, points: &[(i32, i32); N], width: i32, color: u32) {
        let p = CreatePen(PS_SOLID, width, rgb(color));
        let old = SelectObject(self.dc, p);
        let path = points.map(|(x, y)| POINT { x, y });
        Polyline(self.dc, path.as_ptr(), path.len() as i32);
        SelectObject(self.dc, old);
        DeleteObject(p);
    }
    unsafe fn draw(&self, v: &View, bounds: RECT) {
        let (bg, surface, fg, sub, accent, tint, rule, hover, soft, switch) = if v.dark {
            (
                0x1c1d20, 0x26272a, 0xf4f4f5, 0xb7b9be, 0xff986d, 0x4c3229, 0x37383b, 0x303135,
                0x1c1d20, 0x989a9f,
            )
        } else {
            (
                0xf5f5f6, 0xffffff, 0x1d1e21, 0x62656b, 0xbd4219, 0xffeade, 0xe3e3e5, 0xf7f7f8,
                0xf0f0f2, 0x777b81,
            )
        };
        let tr = |a, b| if v.english { b } else { a };
        let hot = |id| v.hover == id || v.pressed == id;
        let arrow = |x, y| self.line(&[(x - 4, y - 2), (x, y + 2), (x + 4, y - 2)], 2, sub);
        self.rect(0, 0, WIDTH, HEIGHT, 0, bg);
        let palette = Palette {
            on_accent: if v.dark { bg } else { surface },
            surface,
            fg,
            sub,
            accent,
            tint,
            rule,
            hover,
            switch,
        };
        if v.about {
            self.draw_about(v, &palette);
            self.focus_ring(v, accent);
            return;
        }
        if bounds.top < 70 {
            if hot(10) {
                self.rect(12, 10, 285, 56, 8, surface)
            }
            // The entire output block opens the device picker, on every tab.
            self.brand(20, 17, tint, accent);
            self.text(&v.detail, 74, 26, 194, 17, true, fg, 0);
            arrow(282, 27);
            let dot = if v.active {
                if v.dark {
                    0x66d9a2
                } else {
                    0x148555
                }
            } else if v.paused {
                switch
            } else {
                0xe79a32
            };
            self.rect(75, 46, 7, 7, 4, dot);
            self.text(&v.title, 89, 49, 204, 13, false, sub, 0);
            let ink = if v.paused {
                if v.dark {
                    0x271910
                } else {
                    0xffffff
                }
            } else {
                fg
            };
            self.rect(308, 20, 100, 36, 7, if hot(5) { accent } else { rule });
            self.rect(
                309,
                21,
                98,
                34,
                6,
                if v.paused {
                    accent
                } else if hot(5) {
                    tint
                } else {
                    surface
                },
            );
            if v.paused {
                for i in 0..10 {
                    self.rect(322 + i, 32 + i / 2, 1, 12 - i, 0, ink);
                }
            } else {
                for x in [324, 330] {
                    self.rect(x, 32, 3, 12, 1, ink);
                }
            }
            self.text(&v.pause, 334, 38, 68, 14, true, ink, DT_CENTER);
        }
        if bounds.top < 110 && bounds.bottom >= 70 {
            let nav = [
                tr("音频", "Audio"),
                tr("脉冲", "Pulse"),
                tr("设置", "Settings"),
                tr("诊断", "Diagnostics"),
            ];
            for (i, label) in nav.iter().enumerate() {
                let x = LEFT + i as i32 * TAB;
                let sel = i == v.tab;
                if hot(i + 1) {
                    self.rect(x, 72, TAB, 36, 7, surface);
                }
                self.text(
                    label,
                    x,
                    87,
                    TAB,
                    14,
                    sel,
                    if sel || hot(i + 1) { fg } else { sub },
                    DT_CENTER,
                );
                if sel {
                    self.rect(x + TAB / 2 - 11, 103, 22, 3, 2, accent)
                }
            }
        }
        let step = row_height(v.tab);
        let bottom = TOP + step * v.rows.len() as i32;
        if bounds.bottom >= TOP && bounds.top <= bottom {
            self.rect(LEFT, TOP, RIGHT - LEFT, bottom - TOP, 9, rule);
            self.rect(
                LEFT + 1,
                TOP + 1,
                RIGHT - LEFT - 2,
                bottom - TOP - 2,
                8,
                surface,
            );
            for (i, (id, label, value)) in v.rows.iter().enumerate() {
                let id = *id;
                let top = TOP + step * i as i32;
                let y = top + step / 2;
                if bounds.bottom < top || bounds.top > top + step {
                    continue;
                }
                if i > 0 {
                    self.rect(LEFT + 16, top, END - LEFT - 16, 1, 0, rule)
                }
                if id != 0 && id != 12 && hot(id) {
                    self.rect(LEFT + 2, top + 2, RIGHT - LEFT - 4, step - 4, 6, hover)
                }
                let fallback = id == 15 && v.fallback;
                self.text(
                    label,
                    32,
                    y - if fallback { 10 } else { 0 },
                    if id == 11 { 125 } else { 167 },
                    14,
                    false,
                    fg,
                    0,
                );
                if fallback {
                    self.text(value, 32, y + 10, 300, 12, false, sub, 0);
                }
                match id {
                    0 => self.text(value, 204, y, END - 204, 14, false, sub, DT_RIGHT),
                    11 => {
                        self.rect(WAVE_X, y - 17, SEGMENT * 3, 34, 7, soft);
                        for (i, text) in [
                            tr("粉红噪声", "Pink"),
                            tr("白噪声", "White"),
                            tr("正弦波", "Sine"),
                        ]
                        .iter()
                        .enumerate()
                        {
                            let x = WAVE_X + i as i32 * SEGMENT;
                            let sel = i == v.wave;
                            if sel || hot(51 + i) {
                                self.rect(
                                    x + 2,
                                    y - 15,
                                    SEGMENT - 4,
                                    30,
                                    6,
                                    if sel { surface } else { rule },
                                );
                            }
                            self.text(
                                text,
                                x,
                                y,
                                SEGMENT,
                                13,
                                sel,
                                if sel { accent } else { sub },
                                DT_CENTER,
                            );
                        }
                    }
                    12 => {
                        for (id, x, enabled) in [
                            (54, LEVEL_X, v.db > LEVELS[0]),
                            (55, END - 32, v.db < LEVELS[9]),
                        ] {
                            self.rect(x, y - 16, 32, 32, 6, if hot(id) { tint } else { soft });
                            let col = if !enabled {
                                switch
                            } else if hot(id) {
                                accent
                            } else {
                                fg
                            };
                            self.rect(x + 10, y - 1, 12, 2, 1, col);
                            if id == 55 {
                                self.rect(x + 15, y - 6, 2, 12, 1, col)
                            }
                        }
                        self.text(
                            value,
                            LEVEL_X + 32,
                            y,
                            94,
                            14,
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
                        self.toggle(y, checked, hot(id), &palette);
                    }
                    40..=42 => {
                        self.rect(
                            END - 136,
                            y - 14,
                            136,
                            28,
                            5,
                            if hot(id) { tint } else { soft },
                        );
                        self.text(
                            value,
                            END - 136,
                            y,
                            136,
                            13,
                            false,
                            if id == 42 || hot(id) { accent } else { fg },
                            DT_CENTER,
                        );
                    }
                    _ => {
                        self.text(
                            value,
                            199,
                            y,
                            END - 220,
                            14,
                            false,
                            if hot(id) { accent } else { sub },
                            DT_RIGHT,
                        );
                        arrow(END - 6, y);
                    }
                }
            }
        }
        if bounds.bottom >= bottom && v.tab == 2 {
            if hot(about::OPEN) {
                self.rect(16, 315, 180, 36, 7, tint);
            }
            let ink = if hot(about::OPEN) { accent } else { sub };
            self.rect(22, 325, 16, 16, 8, ink);
            self.rect(24, 327, 12, 12, 6, if hot(about::OPEN) { tint } else { bg });
            self.rect(29, 329, 2, 2, 1, ink);
            self.rect(29, 332, 2, 5, 1, ink);
            self.text(
                tr("关于与更新", "About & updates"),
                46,
                333,
                143,
                13,
                false,
                ink,
                0,
            );
            if hot(6) {
                self.rect(328, 315, 80, 36, 7, tint);
            }
            self.text(
                tr("退出应用", "Quit app"),
                328,
                333,
                80,
                13,
                false,
                if hot(6) { accent } else { sub },
                DT_CENTER,
            );
        }
        if bounds.bottom >= bottom && v.tab == 3 {
            self.text(&v.stats, LEFT, 333, RIGHT - LEFT, 13, false, sub, DT_CENTER);
        }
        self.focus_ring(v, accent);
    }
    unsafe fn toggle(&self, y: i32, checked: bool, hot: bool, p: &Palette) {
        self.rect(
            END - 40,
            y - 10,
            40,
            20,
            10,
            if checked { p.accent } else { p.switch },
        );
        if !checked {
            self.rect(
                END - 39,
                y - 9,
                38,
                18,
                9,
                if hot { p.hover } else { p.surface },
            );
        }
        self.rect(
            if checked { END - 16 } else { END - 36 },
            y - 6,
            12,
            12,
            6,
            if checked { p.on_accent } else { p.switch },
        );
    }
    unsafe fn brand(&self, x: i32, y: i32, tint: u32, accent: u32) {
        self.rect(x, y, 42, 42, 11, tint);
        for (i, height) in [8, 17, 24, 13, 7].iter().enumerate() {
            self.rect(
                x + 10 + 5 * i as i32,
                y + 21 - height / 2,
                2,
                *height,
                1,
                accent,
            );
        }
    }
    unsafe fn focus_ring(&self, v: &View, accent: u32) {
        if let Some((_, x, y, w, h)) = buttons(v).find(|b| b.0 == v.focus) {
            let p = CreatePen(PS_SOLID, 2, rgb(accent));
            let old = SelectObject(self.dc, p);
            let brush = SelectObject(self.dc, GetStockObject(NULL_BRUSH));
            RoundRect(self.dc, x + 2, y + 2, x + w - 2, y + h - 2, 10, 10);
            SelectObject(self.dc, brush);
            SelectObject(self.dc, old);
            DeleteObject(p);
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
                    fonts: RefCell::new(Vec::with_capacity(6)),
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
