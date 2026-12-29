// A static, procedural cover for the output panel. Render only on a theme change.
use super::*;
const W: usize = 1160;
const H: usize = 360;
type Color = [f32; 3];
fn mix(a: Color, b: Color, t: f32) -> Color {
    let k = t.clamp(0., 1.);
    std::array::from_fn(|i| a[i] + k * (b[i] - a[i]))
}
fn noise(mut i: u32) -> f32 {
    i ^= i >> 16;
    i = i.wrapping_mul(0x7feb352d);
    i ^= i >> 15;
    i = i.wrapping_mul(0x846ca68b);
    (i ^ (i >> 16)) as f32 / u32::MAX as f32 - 0.5
}
fn ridge(i: f32, seed: u32) -> f32 {
    let mut sum = 0.;
    for (n, step) in [80., 36., 18., 9., 4.5, 2., 1.].iter().enumerate() {
        let x = i / step;
        let k = x as u32 + seed + 5000 * n as u32;
        let t = x.fract();
        sum += (noise(k) * (1. - t) + noise(k + 1) * t) * step.powf(0.79);
    }
    sum
}
fn render(dark: bool) -> Vec<u32> {
    let mut data = vec![0; W * H];
    let sky = if dark {
        [46., 48., 91.]
    } else {
        [205., 112., 103.]
    };
    let bloom = if dark {
        [246., 133., 111.]
    } else {
        [255., 189., 122.]
    };
    let sun = if dark {
        [255., 207., 161.]
    } else {
        [255., 246., 196.]
    };
    let hills = if dark {
        [
            [155., 86., 109.],
            [111., 68., 101.],
            [76., 56., 90.],
            [47., 43., 75.],
            [27., 30., 52.],
        ]
    } else {
        [
            [238., 141., 94.],
            [208., 99., 71.],
            [162., 74., 69.],
            [105., 54., 65.],
            [59., 40., 56.],
        ]
    };
    for i in 0..W {
        let x = i as f32 * 0.5;
        let dx = x - 427.;
        let left = ((395. - x) / 150.).clamp(0., 1.);
        let ranges = [
            89. + (x * 0.032).cos() * 6. - dx.abs() * 0.13 + ridge(x, 146) * 0.64,
            100. + (x * 0.024).sin() * 6. - dx.abs() * 0.15 + ridge(x, 618) * 0.52,
            114. + (x * 0.031).cos() * 4. - (x - 427.).abs() * 0.16 + ridge(x, 96) * 0.46,
            125. + (x * 0.016).cos() * 6. - (x - 470.).abs() * 0.22 + ridge(x, 380) * 0.4,
            159. - (x - 418.).abs() * 0.41 + ridge(x, 52) * 0.45,
        ];
        for j in 0..H {
            let y = j as f32 * 0.5;
            let grain = noise((j * W + i) as u32);
            let d = (dx * dx + (y - 69.).powi(2)).sqrt();
            let mut c = mix(sky, bloom, 0.75 + y * 0.003 - d * 0.004);
            c = mix(c, bloom, y / 147.);
            c = mix(c, sun, 0.35 * (1. - d / 98.));
            c = mix(c, sun, 32.5 - d);
            for (k, &r) in ranges.iter().enumerate() {
                if y >= r {
                    let haze = if k < 3 { (y - r) * 0.005 } else { 0. };
                    c = mix(hills[k], bloom, haze);
                }
            }
            // A narrow inlet lit by the sunset between the ridgelines.
            if y > 118. && y < ranges[4] && x > 285. {
                let band = noise(j as u32 + 3090);
                let ripple = (dx + band * 20. + (y * 0.7).sin() * 6.).abs();
                let mut water = mix(
                    hills[2],
                    bloom,
                    0.95 - (y - 118.) / 42. - dx.abs() / 190. + band * 0.22,
                );
                water = mix(
                    water,
                    sun,
                    (1. - ripple / (13. + band * 22.)).max(0.) * (0.85 + band),
                );
                c = water;
            }
            c = mix(
                c,
                if dark {
                    [27., 28., 51.]
                } else {
                    [56., 33., 46.]
                },
                left * 0.83,
            );
            let byte = |v: f32| (v + grain * 12.).clamp(0., 255.) as u32;
            data[j * W + i] = (byte(c[0]) << 16) | (byte(c[1]) << 8) | byte(c[2]);
        }
    }
    data
}
thread_local! {static ART: std::cell::RefCell<(bool,Vec<u32>)>=const{std::cell::RefCell::new((false,Vec::new()))};}
pub unsafe fn draw(dc: HDC, dark: bool) {
    ART.with_borrow_mut(|a| {
        if a.0 != dark || a.1.is_empty() {
            *a = (dark, render(dark));
        }
        let mut info: BITMAPINFO = zeroed();
        info.bmiHeader = BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: W as i32,
            biHeight: -(H as i32),
            biPlanes: 1,
            biBitCount: 32,
            ..zeroed()
        };
        let mut corners = [
            POINT { x: 224, y: 24 },
            POINT { x: 804, y: 204 },
            POINT { x: 258, y: 58 },
        ];
        LPtoDP(dc, corners.as_mut_ptr(), 3);
        let r = corners[2].x - corners[0].x;
        let clip = CreateRoundRectRgn(
            corners[0].x,
            corners[0].y,
            corners[1].x + 1,
            corners[1].y + 1,
            r,
            r,
        );
        SelectClipRgn(dc, clip);
        SetStretchBltMode(dc, COLORONCOLOR);
        StretchDIBits(
            dc,
            224,
            24,
            580,
            180,
            0,
            0,
            W as i32,
            H as i32,
            a.1.as_ptr().cast(),
            &info,
            DIB_RGB_COLORS,
            SRCCOPY,
        );
        SelectClipRgn(dc, null_mut());
        DeleteObject(clip);
    });
}
pub fn release() {
    ART.with_borrow_mut(|a| a.1 = Vec::new())
}
