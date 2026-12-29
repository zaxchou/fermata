#![cfg_attr(windows, windows_subsystem = "windows")]
#[cfg(windows)]
mod audio;
#[cfg(any(windows, test))]
mod config;
#[cfg(windows)]
mod desktop;
#[cfg(any(windows, test))]
mod generator;
#[cfg(windows)]
fn main() {
    desktop::run()
}
#[cfg(not(windows))]
fn main() {
    eprintln!("Fermata requires Windows");
}

#[cfg(any(windows, test))]
mod signal {
    use rustfft::{num_complex::Complex32, FftPlanner};

    // An integer number of cycles in every bin makes the entire buffer periodic.
    pub fn noise(rate: u32, db: i32, white: bool) -> Vec<f32> {
        let n = 262144;
        let mut bins = vec![Complex32::default(); n];
        let mut seed = 0x7123fda1u32;
        for k in 1..n / 2 {
            let hz = k as f32 * rate as f32 / n as f32;
            if !(30.0..=18000.0).contains(&hz) {
                continue;
            }
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            bins[k] = Complex32::from_polar(
                if white { 1.0 } else { hz.sqrt().recip() },
                std::f32::consts::TAU * (seed as f32 / u32::MAX as f32),
            );
            bins[n - k] = bins[k].conj();
        }
        FftPlanner::new().plan_fft_inverse(n).process(&mut bins);
        let rms = (bins.iter().map(|z| (z.re as f64).powi(2)).sum::<f64>() / n as f64).sqrt();
        let gain = (10f64.powf(db.clamp(-90, -40) as f64 / 20.) / rms) as f32;
        bins.iter().map(|z| z.re * gain).collect()
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn levels_and_wrap() {
            for rate in [44100, 48000, 96000] {
                for db in [-90, -60, -40] {
                    let x = noise(rate, db, false);
                    let rms = (x.iter().map(|&v| (v as f64).powi(2)).sum::<f64>() / x.len() as f64)
                        .sqrt();
                    assert!((20. * rms.log10() - db as f64).abs() < 0.001);
                    assert!(x.iter().all(|v| v.abs() < 0.1));
                    assert!(
                        (x[0] - x.last().unwrap()).abs()
                            < x.windows(2).map(|p| (p[0] - p[1]).abs()).fold(0., f32::max)
                    );
                }
            }
        }
        #[test]
        fn octave_power() {
            for white in [false, true] {
                let mut x: Vec<_> = noise(48000, -60, white)
                    .into_iter()
                    .map(Complex32::from)
                    .collect();
                FftPlanner::new().plan_fft_forward(x.len()).process(&mut x);
                let band = |a: usize| x[a..a * 2].iter().map(|v| v.norm_sqr()).sum::<f32>();
                for k in [1024, 2048, 4096, 8192] {
                    assert!((band(k * 2) / band(k) - if white { 2. } else { 1. }).abs() < 0.01);
                }
            }
        }
    }
}
