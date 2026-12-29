use super::*;
use std::cell::RefCell;
use windows_sys::Win32::{Graphics::Gdi::*, UI::Input::KeyboardAndMouse::GetKeyState};
pub const WIDTH: i32 = 620;
pub const HEIGHT: i32 = 550;
pub const ACT: u32 = WM_APP + 7;
#[derive(Default)]
pub struct View {
    pub dark: bool,
    pub english: bool,
    pub tab: usize,
    pub title: String,
    pub detail: String,
    pub pause: String,
    pub active: bool,
    pub rows: Vec<(usize, String, String)>,
    pub stats: String,
    pub focus: usize,
    pub hover: usize,
}
thread_local! {pub static VIEW:RefCell<View>=RefCell::default();}
fn buttons(v: &View) -> Vec<(usize, i32, i32, i32, i32)> {
    let mut items = vec![
        (1, 24, 65, 143, 38),
        (2, 167, 65, 143, 38),
        (3, 310, 65, 143, 38),
        (4, 453, 65, 143, 38),
        (5, 460, 145, 116, 42),
    ];
    for (i, (id, _, _)) in v.rows.iter().enumerate() {
        if *id != 0 {
            items.push((*id, 24, 235 + 53 * i as i32, 572, 52))
        }
    }
    items.push((6, 466, 508, 130, 30));
    items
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
                PostMessageW(h, ACT, v.focus, 0);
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
                CLEARTYPE_QUALITY as u32,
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
    unsafe fn draw(&self, v: &View) {
        let (bg, card, fg, muted, accent, tint, divider, hover) = if v.dark {
            (
                0x10191b, 0x1c292b, 0xf1f7f6, 0xa2b9b7, 0x69e1c0, 0x204740, 0x314043, 0x25383a,
            )
        } else {
            (
                0xf2f6f5, 0xffffff, 0x142a2a, 0x506967, 0x006859, 0xd8f4eb, 0xe6eeec, 0xe9f5f1,
            )
        };
        let tr = |a, b| if v.english { b } else { a };
        self.rect(0, 0, WIDTH, HEIGHT, 0, bg);
        // Fermata mark
        let pen = CreatePen(PS_SOLID, 4, rgb(accent));
        let old = SelectObject(self.dc, pen);
        Arc(self.dc, 26, 21, 60, 55, 60, 38, 26, 38);
        SelectObject(self.dc, old);
        DeleteObject(pen);
        self.rect(39, 32, 8, 8, 4, accent);
        self.text("Fermata", 72, 32, 190, 25, true, fg, 0);
        self.text("2.0.0", 490, 33, 104, 14, true, muted, DT_RIGHT);
        self.rect(24, 65, 572, 38, 11, card);
        for (i, label) in [
            tr("音频", "Audio"),
            tr("脉冲", "Pulse"),
            tr("偏好设置", "Preferences"),
            tr("诊断", "Diagnostics"),
        ]
        .iter()
        .enumerate()
        {
            let x = 24 + i as i32 * 143;
            if v.tab == i || v.hover == i + 1 {
                self.rect(x + 3, 68, 137, 32, 9, if v.tab == i { tint } else { hover })
            }
            self.text(
                label,
                x,
                84,
                143,
                15,
                true,
                if v.tab == i { accent } else { muted },
                DT_CENTER,
            );
        }
        self.rect(24, 119, 572, 97, 16, 0x103e3c);
        for (i, n) in [6, 10, 15, 27, 19, 10, 20, 31, 40, 29, 20, 13, 19, 12, 7, 4]
            .iter()
            .enumerate()
        {
            self.rect(
                365 + i as i32 * 5,
                167 - n / 2,
                3,
                *n,
                2,
                if v.active { 0x4ab49a } else { 0x56807a },
            );
        }
        self.rect(
            46,
            145,
            10,
            10,
            5,
            if v.active { 0x76eccc } else { 0xf1c574 },
        );
        self.text(&v.title, 66, 150, 282, 20, true, 0xffffff, 0);
        self.text(&v.detail, 46, 185, 308, 14, false, 0xc1e6dd, 0);
        self.rect(
            460,
            145,
            116,
            42,
            11,
            if v.hover == 5 { 0xafffe7 } else { 0x7cebc9 },
        );
        self.text(&v.pause, 460, 166, 116, 15, true, 0x103e3c, DT_CENTER);
        self.rect(24, 235, 572, 265, 15, card);
        for (i, (id, label, value)) in v.rows.iter().enumerate() {
            let y = 235 + i as i32 * 53;
            if i > 0 {
                self.rect(44, y, 532, 1, 0, divider)
            }
            if *id != 0 && v.hover == *id {
                self.rect(28, y + 3, 564, 47, 10, hover)
            }
            self.text(label, 45, y + 26, 203, 15, false, fg, 0);
            self.text(
                value,
                250,
                y + 26,
                if *id == 0 { 323 } else { 295 },
                15,
                true,
                if *id == 0 { muted } else { accent },
                DT_RIGHT,
            );
            if *id != 0 {
                self.text("›", 555, y + 25, 22, 23, false, muted, DT_CENTER)
            }
        }
        self.text(&v.stats, 28, 523, 427, 13, false, muted, 0);
        self.text(
            tr("退出应用", "Quit Fermata"),
            466,
            523,
            125,
            14,
            true,
            if v.hover == 6 { accent } else { muted },
            DT_RIGHT,
        );
        for (id, x, y, w, h) in buttons(v) {
            if v.focus == id {
                DrawFocusRect(
                    self.dc,
                    &RECT {
                        left: x + 3,
                        top: y + 3,
                        right: x + w - 3,
                        bottom: y + h - 3,
                    },
                );
            }
        }
    }
}
pub unsafe fn paint(h: HWND) {
    let mut ps = zeroed();
    let dest = BeginPaint(h, &mut ps);
    let mut r = zeroed();
    GetClientRect(h, &mut r);
    if r.right > 0 && r.bottom > 0 {
        let dc = CreateCompatibleDC(dest);
        let bmp = CreateCompatibleBitmap(dest, r.right, r.bottom);
        let old = SelectObject(dc, bmp);
        SetBkMode(dc, TRANSPARENT as i32);
        SetMapMode(dc, MM_ANISOTROPIC);
        SetWindowExtEx(dc, WIDTH, HEIGHT, null_mut());
        SetViewportExtEx(dc, r.right, r.bottom, null_mut());
        VIEW.with_borrow(|v| {
            Canvas {
                dc,
                english: v.english,
            }
            .draw(v)
        });
        SetMapMode(dc, MM_TEXT);
        BitBlt(dest, 0, 0, r.right, r.bottom, dc, 0, 0, SRCCOPY);
        SelectObject(dc, old);
        DeleteObject(bmp);
        DeleteDC(dc);
    }
    EndPaint(h, &ps);
}
