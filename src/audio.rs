use crate::timbre::{synth, RATE, VARIANTS};
use crate::{
    data::{Rng, Voice, ARMS, WEAPON_COUNT},
    game::{SoundEvents, BANK_SIZE},
    profile::Save,
};
use macroquad::audio::{
    load_sound_from_bytes, play_sound, set_sound_volume, PlaySoundParams, Sound,
};
use std::f32::consts::TAU;
pub struct Audio {
    fx: Vec<Sound>,
    arms: Vec<Sound>,
    variant: [usize; WEAPON_COUNT],
    last: [f32; BANK_SIZE + WEAPON_COUNT],
    fade: f32,
    tension: f32,
    output_gain: f32,
    pub triggers: u64,
    stem_volumes: [f32; 3],
}
fn hz(m: i32) -> f32 {
    440. * 2.0_f32.powf((m as f32 - 69.) / 12.)
}
fn sine(x: f32) -> f32 {
    (x * TAU).sin()
}
fn saw(x: f32) -> f32 {
    x.fract() * 2. - 1.
}
fn tri(x: f32) -> f32 {
    saw(x).abs() * 2. - 1.
}
fn music(t: f32, layer: usize, noise: f32) -> f32 {
    let step = (t * 8.) as usize;
    let bar = step / 16;
    let i = step % 16;
    let f = t % 0.125;
    let beat = t % 0.5;
    let root = [
        38, 38, 34, 36, 38, 41, 34, 33, 38, 38, 34, 36, 43, 41, 36, 33,
    ][bar % 16];
    let chord = if root == 38 || root == 43 { 3 } else { 4 };
    let b = hz(root);
    let u = t % 2.;
    let duck = (beat * 8.).min(1.);
    if layer == 2 {
        // A syncopated octave figure and a little dotted delay ride over boss waves.
        let riff = |phase: usize, v: f32| {
            let semis = [
                0,
                12,
                7,
                12 + chord,
                0,
                7,
                19,
                12,
                0,
                12,
                7,
                12 + chord,
                19,
                24,
                19,
                7,
            ][phase % 16];
            let a = hz(root + semis) * v;
            (tri(a) * 0.25 + saw(a * 1.005) * 0.12 + sine(a * 2.) * 0.14)
                * (-v * 23.).exp()
                * (v * 700.).min(1.)
        };
        let fill = if bar % 2 == 1 && i > 11 {
            noise * 0.17 * (-f * 29.).exp()
        } else {
            0.
        };
        return (riff(i, f) + 0.36 * riff(i + 13, f)) * duck + fill;
    }
    if layer == 0 {
        let pad = [0, 7, 12 + chord, 19]
            .iter()
            .map(|&k| {
                let freq = hz(root + 12 + k);
                tri(freq * u) + 0.45 * tri(freq * u * 1.005)
            })
            .sum::<f32>()
            * 0.052
            * (u * 4.).min(1.)
            * ((2. - u) * 3.).min(1.);
        let note = [12, 19, 24, 12 + chord, 31, 24, 19, 12 + chord][(step / 2 + bar / 4) % 8];
        let v = t % 0.25;
        let pluck = (sine(hz(root + note) * v) + 0.22 * sine(hz(root + note + 12) * v))
            * (-v * 15.).exp()
            * 0.17;
        let lead = [69, 72, 74, 0, 77, 76, 74, 72, 69, 0, 67, 69, 0, 64, 65, 0][(step / 4) % 16];
        let melody = if lead > 0 && bar % 8 >= 4 {
            (tri(hz(lead) * beat + sine(t * 5.) * 0.03) + 0.23 * saw(hz(lead) * beat))
                * 0.11
                * (1. - beat * 2.)
        } else {
            0.
        };
        ((pad + pluck + melody) * 0.81 + sine(b * u) * 0.1) * (0.54 + 0.46 * duck)
    } else {
        let kick = sine(beat * 51. + 2.7 * (1. - (-beat * 55.).exp())) * (-beat * 12.).exp() * 0.72;
        let snare = if i / 4 % 2 == 1 {
            (noise * 0.35 + sine(beat * 185.) * 0.22) * (-beat * 18.).exp()
        } else {
            0.
        };
        let hat = noise
            * (-f * if i % 4 == 2 { 32. } else { 103. }).exp()
            * if i % 2 == 1 { 0.07 } else { 0.17 };
        let sub = if matches!(i, 0 | 3 | 4 | 6 | 7 | 9 | 10 | 12 | 14 | 15) {
            let a = b * f * if i == 7 || i == 14 { 2. } else { 1. };
            (saw(a) * 0.14 + tri(a * 0.5) * 0.27 + sine(a) * 0.12) * (1. - f * 6.)
        } else {
            0.
        };
        kick + snare + hat + sub * duck
    }
}
fn wav(k: usize) -> Vec<u8> {
    if k < 4 {
        return encode(&synth(
            [Voice::Critical, Voice::Blast, Voice::Contact, Voice::Drone][k],
            0,
        ));
    }
    let seconds = [
        0.14, 0.35, 0.12, 1.1, 0.62, 0.28, 0.82, 0.1, 32., 32., 32., 0.21, 1.58, 1.31,
    ][k - 4];
    let n = (seconds * RATE as f32) as u32;
    let mut out = header(n);
    wave_data(k, n, seconds, &mut out);
    out
}
fn encode(pcm: &[f32]) -> Vec<u8> {
    let mut out = header(pcm.len() as u32);
    for &x in pcm {
        out.extend(((x.clamp(-1., 1.) * 30000.) as i16).to_le_bytes())
    }
    out
}
fn header(n: u32) -> Vec<u8> {
    let mut out = Vec::with_capacity(44 + n as usize * 2);
    out.extend(b"RIFF");
    out.extend((36 + n * 2).to_le_bytes());
    out.extend(b"WAVEfmt ");
    for j in [16u32, 65537, 44100, 88200, 1048578] {
        out.extend(j.to_le_bytes())
    }
    out.extend(b"data");
    out.extend((n * 2).to_le_bytes());
    out
}
fn wave_data(k: usize, n: u32, seconds: f32, out: &mut Vec<u8>) {
    let mut rng = Rng(905);
    let mut low = 0.;
    for j in 0..n {
        let t = j as f32 / RATE as f32;
        let f = t / seconds;
        let noise = rng.unit() * 2. - 1.;
        low += 0.15 * (noise - low);
        let v = match k {
            4 => low * 1.5 + noise * 0.24 + 0.35 * sine(t * 220. - t * t * 490.),
            5 => saw(t * 125. - t * t * 112.) * 0.7 + low * 0.76 + sine(t * 76.) * 0.43,
            6 => sine(t * if t < 0.04 { 880. } else { 1320. }) * 0.46,
            7 => {
                sine(t * 49.) * 0.52
                    + low
                    + saw(t * 146. + t * t * 275.) * 0.34
                    + sine(t * 587.) * 0.21
            }
            8 => {
                sine(t * hz([62, 69, 74, 77, 81][(f * 5.) as usize % 5])) * 0.49
                    + tri(t * 294.) * 0.28
            }
            9 => low * 1.6 + sine(t * 125. + t * t * 1180.) * 0.27,
            10 => tri(146.8 * t) * 0.56 + tri(220. * t) * 0.4 + sine(294. * t) * 0.19,
            11 => sine(t * 740.) * 0.36 + tri(t * 370.) * 0.2,
            15 => sine(t * 659.25) * 0.55 + tri(t * 1318.5) * 0.22,
            16 => {
                let mut chord = 0.;
                for (i, note) in [50, 57, 62, 65, 69, 76].into_iter().enumerate() {
                    let u = t - i as f32 * 0.092;
                    if u >= 0. {
                        let phase = hz(note) * u;
                        chord += (0.34 * sine(phase) + 0.11 * tri(phase * 2.005))
                            * (-u * 3.8).exp()
                            * (u * 350.).min(1.)
                    }
                }
                chord + low * 0.26 * (-t * 5.).exp()
            }
            17 => {
                (sine(164. * t - 49. * t * t) + tri(82. * t - 24.5 * t * t) * 0.62) * 0.4
                    + low * 0.22
            }
            _ => music(t, k - 12, noise),
        };
        let env = if (12..15).contains(&k) {
            1.
        } else {
            (1. - f).powf(if k == 16 { 0.58 } else { 2. }) * (t * 900.).min(1.)
        };
        out.extend(((v * env).clamp(-1., 1.).mul_add(30000., 0.) as i16).to_le_bytes())
    }
}
impl Audio {
    pub async fn new() -> Self {
        let mut fx = vec![];
        for k in 0..BANK_SIZE {
            fx.push(load_sound_from_bytes(&wav(k)).await.unwrap())
        }
        let mut arms = Vec::with_capacity(WEAPON_COUNT * VARIANTS);
        for arm in ARMS {
            for variant in 0..VARIANTS {
                arms.push(
                    load_sound_from_bytes(&encode(&synth(arm.voice, variant)))
                        .await
                        .unwrap(),
                );
            }
        }
        for s in &fx[12..15] {
            play_sound(
                s,
                PlaySoundParams {
                    looped: true,
                    volume: 0.,
                },
            )
        }
        Self {
            fx,
            arms,
            variant: [0; WEAPON_COUNT],
            last: [-10.; BANK_SIZE + WEAPON_COUNT],
            fade: 0.,
            tension: 0.,
            output_gain: 1.,
            triggers: 0,
            stem_volumes: [0.; 3],
        }
    }
    pub fn set_output_gain(&mut self, gain: f32) {
        self.output_gain = gain.clamp(0., 1.);
    }
    pub fn update(
        &mut self,
        save: &Save,
        events: SoundEvents,
        t: f32,
        fight: bool,
        boss: bool,
        dt: f32,
    ) {
        self.fade = (self.fade + if fight { dt * 2. } else { -dt * 1.4 }).clamp(0., 1.);
        let attacks = events.attacks.iter().filter(|&&on| on).count();
        let mix = save.sound as f32 * 0.074 * self.output_gain;
        let music = save.music as f32 * self.output_gain;
        let headroom = 1. / (1. + 0.44 * attacks.saturating_sub(1) as f32).sqrt();
        for (k, arm) in ARMS.iter().enumerate() {
            if !events.attacks[k] || mix == 0. || t - self.last[BANK_SIZE + k] < 0.043 {
                continue;
            }
            let index = k * VARIANTS + self.variant[k];
            self.variant[k] = (self.variant[k] + 1) % VARIANTS;
            self.last[BANK_SIZE + k] = t;
            self.triggers += 1;
            play_sound(
                &self.arms[index],
                PlaySoundParams {
                    looped: false,
                    volume: mix * arm.gain * headroom,
                },
            );
        }
        for k in (0..12).chain(15..BANK_SIZE) {
            if mix > 0.
                && events.effects[k]
                && t - self.last[k]
                    > if matches!(k, 0 | 2 | 4 | 6) {
                        0.11
                    } else {
                        0.055
                    }
            {
                self.last[k] = t;
                self.triggers += 1;
                play_sound(
                    &self.fx[k],
                    PlaySoundParams {
                        looped: false,
                        volume: mix
                            * [
                                0.32, 0.77, 0.37, 0.39, 0.46, 1.1, 0.34, 1., 0.81, 0.9, 0.74, 0.69,
                                0., 0., 0., 0.80, 1.31, 0.95,
                            ][k],
                    },
                )
            }
        }
        self.tension = (self.tension + if fight && boss { dt } else { -2. * dt }).clamp(0., 1.);
        // Each update crosses the WASAPI mixer queue. Send only actual changes.
        let levels = [
            music * 0.116,
            music * 0.089 * self.fade,
            music * 0.076 * self.tension,
        ];
        for (i, volume) in levels.into_iter().enumerate() {
            if self.stem_volumes[i] != volume {
                set_sound_volume(&self.fx[12 + i], volume);
                self.stem_volumes[i] = volume;
            }
        }
    }
}

#[test]
fn waveform_levels() {
    for k in 0..BANK_SIZE {
        let pcm = wav(k);
        assert_eq!(&pcm[..4], b"RIFF");
        let mut energy = 0.;
        let mut peak = 0.;
        let mut clipped = 0;
        for pair in pcm[44..].as_chunks::<2>().0 {
            let x = i16::from_le_bytes([pair[0], pair[1]]) as f64 / 30000.;
            energy += x * x;
            if x.abs() > peak {
                peak = x.abs()
            }
            if x.abs() >= 1. {
                clipped += 1
            }
        }
        let n = ((pcm.len() - 44) / 2) as f64;
        assert!(
            peak > 0.12 && (energy / n).sqrt() < 0.5 && clipped as f64 / n < 0.02,
            "sample {k}, peak {peak}, clipped {}%",
            clipped as f64 / n * 100.
        );
    }
}

#[test]
fn weapon_bank() {
    let mut seen = std::collections::HashSet::new();
    let mut preview = vec![];
    for (k, arm) in ARMS.iter().enumerate() {
        for variation in 0..VARIANTS {
            let clip = synth(arm.voice, variation);
            let wav = encode(&clip);
            assert!(seen.insert(wav));
            assert_eq!((clip[0], clip.last().copied()), (0., Some(0.)));
            let rms = (clip.iter().map(|v| v * v).sum::<f32>() / clip.len() as f32).sqrt();
            assert!(
                clip.iter().all(|v| v.abs() <= 0.92) && (0.06..0.36).contains(&rms),
                "voice {k} variation {variation} rms {rms}"
            );
            if variation == 0 {
                println!("{} RMS {:.3}", crate::data::ARMS[k].name, rms * arm.gain);
                preview.extend(clip.iter().map(|x| x * arm.gain));
                preview.resize(preview.len() + RATE / 4, 0.);
            }
        }
    }
    if std::env::var_os("BLOOM_PREVIEW").is_some() {
        std::fs::create_dir_all("captures").unwrap();
        std::fs::write("captures/armory.wav", encode(&preview)).unwrap();
    }
}
