//! Offline synthesis. The mixer only picks an already decoded variation on attack.
use crate::data::{Rng, Voice};
use std::f32::consts::TAU;
pub const VARIANTS: usize = 3;
pub const RATE: usize = 44100;

fn sin(cycles: f32) -> f32 {
    (cycles * TAU).sin()
}
fn decay(t: f32, s: f32) -> f32 {
    (-t / s).exp()
}
// Integral of a pitch curve with an exponential glide.
fn bend(t: f32, from: f32, to: f32, s: f32) -> f32 {
    to * t + (from - to) * s * (1. - decay(t, s))
}
fn bell(t: f32, f: f32, s: f32) -> f32 {
    let p = t * f;
    (sin(p) + 0.39 * sin(p * 1.498) + 0.24 * sin(p * 2.715) * decay(t, s * 0.4)) * decay(t, s)
}
fn drum(t: f32, hz: f32, s: f32) -> f32 {
    let p = bend(t, hz * 4.8, hz, 0.012);
    (sin(p) + 0.32 * sin(2.03 * p) + 0.13 * sin(3. * p)) * decay(t, s)
}
fn puff(t: f32, at: f32, width: f32) -> f32 {
    let u = (t - at) / width;
    (-u * u).exp()
}
#[derive(Default)]
struct Air {
    bass: f32,
    mid: f32,
    high: f32,
}
impl Air {
    fn filter(&mut self, x: f32) -> (f32, f32, f32) {
        self.bass += 0.027 * (x - self.bass);
        self.mid += 0.17 * (x - self.mid);
        self.high += 0.58 * (x - self.high);
        (
            self.bass * 6.,
            (self.mid - self.bass) * 3.,
            (self.high - self.mid) * 1.7,
        )
    }
}

pub fn synth(k: Voice, variant: usize) -> Vec<f32> {
    let seconds = match k {
        Voice::Sunspot => 0.29,
        Voice::Buckshot => 0.55,
        Voice::LiveWire => 0.34,
        Voice::Longshot => 0.68,
        Voice::Firework => 0.57,
        Voice::Needler => 0.17,
        Voice::MoonEdge => 0.49,
        Voice::RedThread => 0.26,
        Voice::FaultLine => 0.73,
        Voice::Lancer => 0.42,
        Voice::Halo => 0.76,
        Voice::Riptide => 0.54,
        Voice::Sting => 0.35,
        Voice::ColdSnap => 0.67,
        Voice::Critical => 0.19,
        Voice::Blast => 0.78,
        Voice::Contact => 0.17,
        Voice::Drone => 0.28,
    };
    let n = (seconds * RATE as f32) as usize;
    let mut rng = Rng(9293 + k as u64 * 1117 + variant as u64 * 433);
    let pitch = [1., 0.954, 1.046][variant];
    let mut air = Air::default();
    let mut pcm = Vec::with_capacity(n);
    let mut dc = 0.;
    for i in 0..n {
        let t = i as f32 / RATE as f32 * pitch;
        let (rumble, wind, hiss) = air.filter(2. * rng.unit() - 1.);
        let edge = 0.65 * hiss + 0.35 * wind;
        let crack = edge * decay(t, 0.013);
        let v = match k {
            Voice::Sunspot => {
                // Two offset solar pops.
                let pop = |u: f32| {
                    drum(u, 165., 0.036) * 0.76
                        + sin(bend(u, 1320., 377., 0.019)) * decay(u, 0.032) * 0.46
                        + edge * decay(u, 0.012) * 0.86
                };
                pop(t)
                    + if t > 0.045 {
                        0.78 * pop((t - 0.045) * 1.17)
                    } else {
                        0.
                    }
            }
            Voice::Buckshot => {
                // Several closely spaced transients, then a latch closing.
                let flare = (0..5)
                    .map(|j| puff(t, 0.002 + j as f32 * 0.008, 0.004))
                    .sum::<f32>();
                let lock = (t - 0.147).max(0.);
                1.07 * drum(t, 71., 0.084)
                    + 0.97 * (wind + 0.38 * hiss) * flare
                    + rumble * decay(t, 0.092)
                    + 0.38 * (bell(lock, 590., 0.032) + edge * puff(t, 0.151, 0.008))
                    + 0.19 * bell((t - 0.193).max(0.), 920., 0.025)
            }
            Voice::LiveWire => {
                // Short, uneven arcs modulate the carrier.
                let gate = (sin(t * 42. + sin(t * 13.) * 0.26) * 1.6 + 0.35).clamp(0., 1.);
                let p = bend(t, 1020., 180., 0.062);
                (sin(p + sin(p * 1.52) * 0.56) * 0.72 + hiss * 0.52 + wind * 0.58)
                    * (0.27 + gate)
                    * decay(t, 0.088)
                    + drum(t, 115., 0.056) * 0.64
                    + crack
            }
            Voice::Longshot => {
                let p = bend(t, 1920., 165., 0.052);
                let split = sin(p) + 0.48 * sin(p * 1.019) + 0.21 * sin(p * 2.);
                1.18 * drum(t, 63., 0.11)
                    + crack
                    + 0.46 * split * decay(t, 0.103)
                    + 0.43 * wind * puff(t, 0.069, 0.042)
                    + 0.19 * bell(t, 554., 0.19)
            }
            Voice::Firework => {
                let rocket = sin(bend(t, 132., 722., 0.144) + sin(t * 38.) * 0.23);
                1.14 * drum(t, 76., 0.088)
                    + crack
                    + (rumble * 0.75 + wind * 0.38 + rocket * 0.29) * puff(t, 0.109, 0.092)
            }
            Voice::Needler => {
                0.68 * drum(t, 228., 0.022)
                    + 0.82 * crack
                    + 0.46 * sin(bend(t, 610., 1470., 0.019)) * decay(t, 0.02)
                    + 0.24 * wind * puff(t, 0.041, 0.013)
            }
            Voice::MoonEdge => {
                // A moving noise band crosses the sustained edge of the blade.
                let cut = t - 0.042;
                (wind + 0.52 * rumble) * puff(t, 0.063, 0.037)
                    + 0.55 * hiss * puff(t, 0.043, 0.021)
                    + 0.4 * sin(bend(t, 931., 112., 0.045)) * puff(t, 0.064, 0.041)
                    + 0.43 * bell(cut.max(0.), 1180., 0.11)
                    + 0.18 * bell(cut.max(0.), 1190., 0.086)
            }
            Voice::RedThread => {
                let pair = puff(t, 0.019, 0.013) + 0.82 * puff(t, 0.082, 0.014);
                (wind + 0.48 * hiss + 0.45 * sin(bend(t, 1050., 167., 0.044))) * pair
                    + 0.29 * bell(t, 1568., 0.032)
                    + 0.32 * bell((t - 0.075).max(0.), 1046., 0.04)
            }
            Voice::FaultLine => {
                let echo = (t - 0.085).max(0.);
                drum(t, 53., 0.138) * 1.15
                    + 0.7 * drum(echo, 73., 0.086)
                    + rumble * decay(t, 0.15)
                    + 0.64 * wind * decay(t, 0.045)
                    + 0.42 * bell(t, 237., 0.135)
                    + edge * (puff(t, 0.19, 0.014) + puff(t, 0.238, 0.012)) * 0.28
            }
            Voice::Lancer => {
                drum(t, 127., 0.054) * 0.76
                    + 0.67 * crack
                    + 0.46 * sin(bend(t, 284., 1780., 0.039)) * decay(t, 0.042)
                    + 0.48 * wind * puff(t, 0.056, 0.033)
                    + 0.33 * bell((t - 0.055).max(0.), 902., 0.091)
            }
            Voice::Halo => {
                let shimmer = sin(t * 6.8) * 0.21 + 0.79;
                let chime =
                    bell(t, 293.66, 0.20) + 0.62 * bell(t, 440., 0.18) + 0.47 * bell(t, 880., 0.16);
                0.82 * drum(t, 69., 0.108)
                    + 0.51 * chime * shimmer
                    + wind * 0.29 * puff(t, 0.106, 0.06)
            }
            Voice::Riptide => {
                let p = bend(t, 78., 18., 0.134);
                let rotor = (0.54 + 0.44 * sin(p))
                    * (0.41 * wind + 0.52 * rumble + 0.43 * sin(8. * p) + 0.27 * sin(24. * p));
                rotor * decay(t, 0.165)
                    + 0.44 * bell(t, 735., 0.08)
                    + 0.51 * crack
                    + 0.5 * drum(t, 145., 0.076)
            }
            Voice::Sting => {
                let rake = puff(t, 0.022, 0.015) + puff(t, 0.058, 0.017) + puff(t, 0.096, 0.016);
                (wind * 0.66 + hiss * 0.38 + sin(bend(t, 760., 123., 0.07)) * 0.32) * rake
                    + 0.53 * drum(t, 136., 0.053)
                    + 0.3 * hiss * puff(t, 0.134, 0.049)
            }
            Voice::ColdSnap => {
                let ice = [1174., 1760., 1397.]
                    .into_iter()
                    .enumerate()
                    .map(|(j, f)| bell((t - j as f32 * 0.032).max(0.), f, 0.129))
                    .sum::<f32>();
                0.33 * ice
                    + 0.68 * drum(t, 192., 0.048)
                    + 0.77 * crack
                    + 0.33 * hiss * puff(t, 0.061, 0.046)
            }
            Voice::Critical => {
                crack * 0.84 + 0.6 * bell(t, 1320., 0.039) + 0.41 * bell(t, 1976., 0.032)
            }
            Voice::Blast => {
                1.12 * drum(t, 48., 0.159)
                    + (rumble + 0.35 * wind) * decay(t, 0.174)
                    + 1.13 * crack
                    + wind * 0.4 * puff(t, 0.144, 0.05)
            }
            Voice::Contact => {
                0.86 * drum(t, 111., 0.034) + 0.91 * crack + wind * decay(t, 0.029) * 0.45
            }
            Voice::Drone => {
                0.76 * sin(bend(t, 810., 267., 0.051) + 0.33 * sin(t * 441.)) * decay(t, 0.071)
                    + crack
            }
        };
        // Two short reflections, a DC blocker and a soft ceiling before conversion.
        let mut v = v;
        for (delay, gain) in [(1499, 0.167), (2647, 0.104)] {
            if i >= delay {
                v += pcm[i - delay] * gain
            }
        }
        dc += (v - dc) * 0.0028;
        let env = (i as f32 / 24.).min(1.) * ((n - 1 - i) as f32 / 903.).min(1.);
        pcm.push((v - dc).tanh() * env * 0.92);
    }
    pcm
}
