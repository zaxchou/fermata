use crate::{
    config::{Profile, Wave},
    signal,
};
use std::f64::consts::{PI, TAU};
pub struct Generator {
    base: Vec<f32>,
    pulse: Vec<f32>,
    pos: usize,
    elapsed: usize,
    interval: usize,
    fade: usize,
    attack: usize,
}
impl Generator {
    pub fn new(rate: u32, p: &Profile) -> Result<Self, &'static str> {
        if !(8000..=384000).contains(&rate) {
            return Err("Unsupported sample rate");
        }
        let base = match p.wave {
            Wave::Sine => {
                if p.hz * 2 >= rate {
                    return Err("Frequency must be below half the sample rate");
                }
                (0..rate)
                    .map(|i| {
                        ((TAU * p.hz as f64 * i as f64 / rate as f64).sin()
                            * 2f64.sqrt()
                            * 10f64.powf(p.db as f64 / 20.)) as f32
                    })
                    .collect()
            }
            _ => signal::noise(rate, p.db, p.wave == Wave::White),
        };
        let pulse = if p.pulse {
            let n = rate * p.duration_ms / 1000;
            (0..n)
                .map(|i| {
                    let window = (PI * i as f64 / (n - 1) as f64).sin().powi(2);
                    (window
                        * (TAU * p.pulse_hz as f64 * i as f64 / rate as f64).sin()
                        * 10f64.powf(p.pulse_db as f64 / 20.)) as f32
                })
                .collect()
        } else {
            vec![]
        };
        Ok(Self {
            base,
            pulse,
            pos: 0,
            elapsed: 0,
            interval: (rate * p.interval) as usize,
            fade: 0,
            attack: rate as usize / 50,
        })
    }
    #[inline]
    pub fn next(&mut self) -> f32 {
        let mut x = self.base[self.pos];
        self.pos += 1;
        if self.pos == self.base.len() {
            self.pos = 0
        }
        if self.fade < self.attack {
            x *= self.fade as f32 / self.attack as f32;
            self.fade += 1
        }
        if !self.pulse.is_empty() {
            if self.elapsed >= self.interval {
                x += self.pulse[self.elapsed - self.interval]
            }
            self.elapsed += 1;
            if self.elapsed == self.interval + self.pulse.len() {
                self.elapsed = self.pulse.len()
            }
        }
        x
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sine() {
        let p = Profile {
            wave: Wave::Sine,
            ..Profile::default()
        };
        assert!(Generator::new(32000, &p).is_err());
        let mut g = Generator::new(48000, &p).unwrap();
        assert_eq!(g.next(), 0.);
        for _ in 1..48000 {
            g.next();
        }
        let rms = ((0..48000).map(|_| g.next().powi(2)).sum::<f32>() / 48000.).sqrt();
        assert!((rms - 0.001).abs() < 1e-6)
    }
    #[test]
    fn burst() {
        let p = Profile {
            wave: Wave::Sine,
            hz: 500,
            pulse: true,
            interval: 10,
            ..Profile::default()
        };
        let mut g = Generator::new(8000, &p).unwrap();
        for _ in 0..80000 {
            assert!(g.next().abs() < 0.002);
        }
        let first: Vec<_> = (0..80000).map(|_| g.next()).collect();
        assert!(first.iter().take(2800).any(|x| x.abs() > 0.02));
        assert!(first[2800..].iter().all(|x| x.abs() < 0.002));
        for v in first {
            assert_eq!(v, g.next())
        }
    }
}

// Keep the gate above our own signal. A hold avoids pumping in speech pauses.
pub struct Gate {
    threshold: f32,
    hold: Option<std::time::Instant>,
    gain: f32,
    step: f32,
    pub quiet: bool,
}
impl Gate {
    pub fn new(p: &Profile, rate: u32) -> Self {
        let pulse = if p.pulse {
            10f32.powf(p.pulse_db as f32 / 20.)
        } else {
            0.
        };
        let threshold = (6.0 * 10f32.powf(p.db as f32 / 20.) + pulse).max(0.032);
        Self {
            threshold,
            hold: None,
            gain: 1.,
            step: 50. / rate as f32,
            quiet: false,
        }
    }
    pub fn observe(&mut self, peak: f32, now: std::time::Instant) {
        if peak > self.threshold {
            self.hold = Some(now + std::time::Duration::from_secs(3))
        }
        self.quiet = self.hold.is_some_and(|until| now < until);
    }
    pub fn apply(&mut self, x: f32) -> f32 {
        self.gain = if self.quiet {
            (self.gain - self.step).max(0.)
        } else {
            (self.gain + self.step).min(1.)
        };
        x * self.gain
    }
}
#[test]
fn gate_attack_hold_release() {
    let mut g = Gate::new(&Profile::default(), 48000);
    let t = std::time::Instant::now();
    g.observe(0.005, t);
    assert!(!g.quiet);
    g.observe(0.1, t);
    assert!(g.quiet);
    for _ in 0..1000 {
        g.apply(1.);
    }
    g.observe(0., t + std::time::Duration::from_secs(2));
    assert_eq!(g.apply(1.), 0.);
    g.observe(0., t + std::time::Duration::from_secs(3));
    assert!(!g.quiet);
    for _ in 0..1000 {
        g.apply(1.);
    }
    assert_eq!(g.apply(1.), 1.);
}
