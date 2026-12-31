// Synthesize only at device setup. The audio callback reads a compact loop
// with one scale factor, without allocations, filter state or transcendentals.
pub struct Noise {
    samples: Box<[i16]>,
    mask: usize,
    pos: usize,
    gain: f32,
}

impl Noise {
    pub fn new(rate: u32, db: i32, white: bool) -> Self {
        // At most 3 Hz between bins, even at high sample rates.
        let n = (rate.div_ceil(3) as usize).next_power_of_two();
        let mut bins = vec![(0f32, 0f32); n];
        let mut seed = 0x7123fda1u32;
        // Positive frequencies alone suffice: the real part of their sum
        // supplies the mirror spectrum. Write in bit-reversed order.
        for k in 1..n / 2 {
            let hz = k as f64 * rate as f64 / n as f64;
            if !(30.0..=18000.0).contains(&hz) {
                continue;
            }
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            let (sin, cos) = (std::f64::consts::TAU * seed as f64 / u32::MAX as f64).sin_cos();
            let a = if white { 1. } else { hz.sqrt().recip() };
            bins[k.reverse_bits() >> (usize::BITS - n.ilog2())] =
                ((a * cos) as f32, (a * sin) as f32);
        }
        // In-place radix-2 inverse transform. Double-precision rotation keeps
        // rounding error small without allocating per-stage twiddle tables.
        let mut size = 2;
        while size <= n {
            let (ds, dc) = (std::f64::consts::TAU / size as f64).sin_cos();
            for chunk in bins.chunks_exact_mut(size) {
                let (left, right) = chunk.split_at_mut(size / 2);
                let (mut s, mut c) = (0f64, 1f64);
                for (l, r) in left.iter_mut().zip(right) {
                    let re = r.0 * c as f32 - r.1 * s as f32;
                    let im = r.0 * s as f32 + r.1 * c as f32;
                    *r = (l.0 - re, l.1 - im);
                    *l = (l.0 + re, l.1 + im);
                    (s, c) = (s * dc + c * ds, c * dc - s * ds);
                }
            }
            size *= 2;
        }
        let peak = bins.iter().map(|x| x.0.abs()).fold(0f32, f32::max);
        let quant = i16::MAX as f32 / peak;
        let samples: Box<[i16]> = bins.iter().map(|x| (x.0 * quant).round() as i16).collect();
        let rms = (samples.iter().map(|&s| (s as f64).powi(2)).sum::<f64>() / n as f64).sqrt();
        let gain = (10f64.powf(db.clamp(-90, -40) as f64 / 20.) / rms) as f32;
        Self {
            samples,
            mask: n - 1,
            pos: 0,
            gain,
        }
    }
    #[inline]
    pub fn next(&mut self) -> f32 {
        let x = self.samples[self.pos] as f32 * self.gain;
        self.pos = (self.pos + 1) & self.mask;
        x
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustfft::{num_complex::Complex32, FftPlanner};
    #[test]
    fn levels_and_wrap() {
        for rate in [8000, 44100, 48000, 96000, 384000] {
            for db in [-90, -60, -40] {
                let mut gen = Noise::new(rate, db, false);
                let x: Vec<_> = (0..gen.samples.len()).map(|_| gen.next()).collect();
                let rms =
                    (x.iter().map(|&v| (v as f64).powi(2)).sum::<f64>() / x.len() as f64).sqrt();
                assert!((20. * rms.log10() - db as f64).abs() < 0.001);
                assert!(x.iter().all(|v| v.abs() < 0.1));
                assert!(
                    (x[0] - x.last().unwrap()).abs()
                        < x.windows(2).map(|p| (p[0] - p[1]).abs()).fold(0., f32::max)
                );
                assert_eq!(gen.next(), x[0]);
            }
        }
    }
    #[test]
    fn spectrum_and_storage() {
        for white in [true, false] {
            for rate in [44100, 48000, 96000, 384000] {
                let mut g = Noise::new(rate, -60, white);
                let n = g.samples.len();
                if rate <= 48000 {
                    assert!(std::mem::size_of_val(&*g.samples) <= 32768);
                }
                let mut x: Vec<_> = (0..n).map(|_| Complex32::from(g.next())).collect();
                FftPlanner::new().plan_fft_forward(n).process(&mut x);
                let band = |a: usize| x[a..2 * a].iter().map(|v| v.norm_sqr()).sum::<f32>();
                for k in [128, 256, 512, 1024] {
                    assert!((band(k * 2) / band(k) - if white { 2. } else { 1. }).abs() < 0.01);
                }
                let mut outside = 0.;
                let mut total = 0.;
                for (i, v) in x[..=n / 2].iter().enumerate() {
                    let hz = i as f64 * rate as f64 / n as f64;
                    total += v.norm_sqr();
                    if !(30.0..=18000.0).contains(&hz) {
                        outside += v.norm_sqr();
                    }
                }
                assert!(outside / total < 1e-7);
            }
        }
    }
}
