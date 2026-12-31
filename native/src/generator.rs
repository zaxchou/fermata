use crate::{
    config::{Profile, Wave},
    signal::Noise,
};
use std::f64::consts::TAU;

// Unit-circle rotation. Reset each second (integer Hz) or pulse so that
// numerical drift can never accumulate over a long-running session.
struct Oscillator {
    sin: f64,
    cos: f64,
    ds: f64,
    dc: f64,
}
impl Oscillator {
    fn new(turns_per_frame: f64) -> Self {
        let (ds, dc) = (TAU * turns_per_frame).sin_cos();
        Self {
            sin: 0.,
            cos: 1.,
            ds,
            dc,
        }
    }
    fn advance(&mut self) {
        (self.sin, self.cos) = (
            self.sin * self.dc + self.cos * self.ds,
            self.cos * self.dc - self.sin * self.ds,
        );
    }
    fn reset(&mut self) {
        self.sin = 0.;
        self.cos = 1.;
    }
}
enum Base {
    Noise(Noise),
    Sine {
        osc: Oscillator,
        gain: f64,
        period: u32,
        pos: u32,
    },
}
impl Base {
    #[inline]
    fn next(&mut self) -> f32 {
        match self {
            Self::Noise(noise) => noise.next(),
            Self::Sine {
                osc,
                gain,
                period,
                pos,
            } => {
                let x = osc.sin * *gain;
                osc.advance();
                *pos += 1;
                if *pos == *period {
                    osc.reset();
                    *pos = 0;
                }
                x as f32
            }
        }
    }
}
struct Pulse {
    carrier: Oscillator,
    window: Oscillator,
    gain: f64,
    pos: u32,
    remaining: u32,
    interval: u32,
    len: u32,
}
impl Pulse {
    fn new(rate: u32, p: &Profile) -> Self {
        let len = rate * p.duration_ms / 1000;
        let interval = rate * p.interval;
        Self {
            carrier: Oscillator::new(p.pulse_hz as f64 / rate as f64),
            window: Oscillator::new(1. / (len - 1) as f64),
            gain: 0.5 * 10f64.powf(p.pulse_db as f64 / 20.),
            pos: 0,
            remaining: interval,
            interval,
            len,
        }
    }
    #[inline]
    fn next(&mut self) -> f32 {
        if self.remaining > 0 {
            self.remaining -= 1;
            return 0.;
        }
        // Remaining is zero during the burst. Advance only for active frames.
        let x = (1. - self.window.cos) * self.carrier.sin * self.gain;
        self.window.advance();
        self.carrier.advance();
        self.pos += 1;
        if self.pos == self.len {
            self.pos = 0;
            self.remaining = self.interval - self.len;
            self.window.reset();
            self.carrier.reset();
            return 0.;
        }
        x as f32
    }
}
pub struct Generator {
    base: Base,
    pulse: Option<Pulse>,
    fade: u32,
    attack: u32,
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
                Base::Sine {
                    osc: Oscillator::new(p.hz as f64 / rate as f64),
                    gain: 2f64.sqrt() * 10f64.powf(p.db as f64 / 20.),
                    period: rate,
                    pos: 0,
                }
            }
            _ => Base::Noise(Noise::new(rate, p.db, p.wave == Wave::White)),
        };
        Ok(Self {
            base,
            pulse: p.pulse.then(|| Pulse::new(rate, p)),
            fade: 0,
            attack: rate / 50,
        })
    }
    #[inline]
    pub fn next(&mut self) -> f32 {
        let mut x = self.base.next();
        if self.fade < self.attack {
            x *= self.fade as f32 / self.attack as f32;
            self.fade += 1;
        }
        if let Some(p) = &mut self.pulse {
            x += p.next();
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
    fn high_rate_pulse_matches_hann_reference() {
        let p = Profile {
            pulse: true,
            duration_ms: 3000,
            interval: 10,
            pulse_hz: 500,
            ..Profile::default()
        };
        let rate = 384000;
        let mut pulse = Pulse::new(rate, &p);
        assert!(std::mem::size_of_val(&pulse) < 128);
        for _ in 0..pulse.interval {
            assert_eq!(pulse.next(), 0.);
        }
        for i in 0..pulse.len {
            let x = pulse.next() as f64;
            if i % 257 == 0 || i == pulse.len - 1 {
                let t = i as f64 / (pulse.len - 1) as f64;
                let reference = (std::f64::consts::PI * t).sin().powi(2)
                    * (TAU * p.pulse_hz as f64 * i as f64 / rate as f64).sin()
                    * 10f64.powf(p.pulse_db as f64 / 20.);
                assert!((x - reference).abs() < 1e-7);
            }
        }
        assert_eq!(pulse.next(), 0.);
    }
    #[test]
    fn sine_stays_in_phase() {
        let p = Profile {
            wave: Wave::Sine,
            hz: 17000,
            ..Profile::default()
        };
        let mut g = Generator::new(44100, &p).unwrap();
        for _ in 0..44100 {
            g.next();
        }
        for i in 0..44100 * 10 {
            let x = g.next();
            if i % 101 == 0 {
                let reference = (TAU * p.hz as f64 * i as f64 / 44100.).sin() * 2f64.sqrt() * 0.001;
                assert!((x as f64 - reference).abs() < 1e-9);
            }
        }
    }
    // Render more than 2^32 frames, including every scheduled pulse. This
    // exercises the generator only, independent of real-time device playback.
    #[test]
    #[ignore = "renders 26 hours of audio offline; run in release mode"]
    fn offline_26_hours() {
        const RATE: u32 = 48_000;
        const HOURS: u64 = 26;
        let p = Profile {
            pulse: true,
            ..Profile::default()
        };
        let mut g = Generator::new(RATE, &p).unwrap();
        let frames = HOURS * 3600 * RATE as u64;
        let per_interval = RATE * p.interval;
        let mut bursts = 0;
        let mut peak = 0f32;
        let mut square_sum = 0f64;
        for _ in 0..frames / per_interval as u64 {
            let mut max = 0f32;
            for _ in 0..per_interval {
                let sample = g.next();
                max = max.max(sample.abs());
                square_sum += (sample as f64).powi(2);
            }
            assert!(max < 0.04);
            if max > 0.02 {
                bursts += 1;
            }
            peak = peak.max(max);
        }
        assert_eq!(bursts, frames / per_interval as u64 - 1);
        let rms = (square_sum / frames as f64).sqrt();
        assert!((0.001..0.0014).contains(&rms));
        println!("frames={frames} bursts={bursts} peak={peak:.6} rms={rms:.6}");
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
