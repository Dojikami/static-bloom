//! Shared run state and the ordered, fixed-step simulation. Each subsystem
//! borrows the run for its phase of the tick. No window or mixer is required.
mod combat;
mod encounters;
mod events;
mod pose;
mod progression;
mod waves;
use super::data::*;
pub use events::*;
use macroquad::prelude::{vec2, Vec2};
pub(crate) use pose::swing;
use std::f32::consts::{PI, TAU};
pub use waves::AfterWave;
pub fn dir(a: f32) -> Vec2 {
    Vec2::from_angle(a)
}
pub const MID: Vec2 = vec2(320., 180.);
fn clamp(v: Vec2) -> Vec2 {
    v.clamp(vec2(40., 52.), vec2(600., 310.))
}
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum Phase {
    Ready,
    Fight,
    Clear,
    Down,
    Level,
    Core,
    Market,
    Won,
    Lost,
}
impl Phase {
    pub fn running(self) -> bool {
        matches!(self, Self::Ready | Self::Fight | Self::Clear | Self::Down)
    }
}

pub const TICKS_PER_SECOND: u16 = 60;
pub const STEP: f32 = 1. / TICKS_PER_SECOND as f32;
pub const MAX_FRAME_TIME: f32 = 0.08;
pub const READY_SECONDS: u16 = 3;
pub const READY_FRAMES: u16 = READY_SECONDS * TICKS_PER_SECOND;
pub const RECAP_READY: u16 = 42;
pub const RECAP_SETTLED: u16 = 100;
pub const DOWN_FRAMES: u16 = 99;

#[derive(Default)]
pub struct Input {
    pub walk: Vec2,
    pub dash: bool,
    pub bloom: bool,
    pub aim: Option<Vec2>,
}
#[derive(Clone)]
pub struct Enemy {
    pub p: Vec2,
    pub k: usize,
    pub hp: f32,
    pub max: f32,
    pub r: f32,
    pub age: f32,
    pub hit: f32,
    pub toxic: f32,
    pub dot: f32,
    pub chill: f32,
    pub cd: f32,
    pub aim: Vec2,
    pub step: usize,
    pub recoil: f32,
    pub contact: f32,
    pub elite: bool,
    pub push: Vec2,
    pub id: usize,
}
// Neither sentinel is a catalog ID. Keep them outside the range of future arms.
pub const HOSTILE_SHOT: usize = usize::MAX;
const INDIRECT_HIT: usize = usize::MAX - 1;
pub struct Shot {
    pub source: usize,
    pub age: f32,
    pub p: Vec2,
    pub v: Vec2,
    pub k: usize,
    pub dmg: f32,
    pub ttl: f32,
    pub pierce: usize,
    pub last: usize,
    pub back: bool,
}
pub struct Drop {
    pub p: Vec2,
    pub med: bool,
    pub age: f32,
}
pub struct Effect {
    pub p: Vec2,
    pub v: Vec2,
    pub c: u32,
    pub t: f32,
    pub ttl: f32,
    pub k: usize,
    pub r: f32,
    pub a: f32,
    pub n: i32,
}
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum Hazard {
    Rail,
    Strike,
    Slam,
    Mark,
    Mine,
}
impl Hazard {
    pub fn windup(self) -> f32 {
        match self {
            Self::Rail | Self::Strike => 1.3,
            Self::Slam => 0.82,
            Self::Mark => 1.15,
            Self::Mine => 0.74,
        }
    }
}
pub struct Zone {
    pub p: Vec2,
    pub r: f32,
    pub t: f32,
    pub kind: Hazard,
}
impl Zone {
    pub fn new(p: Vec2, kind: Hazard) -> Self {
        let r = match kind {
            Hazard::Rail => 16.,
            Hazard::Strike => 34.,
            Hazard::Slam => 58.,
            Hazard::Mark => 41.,
            Hazard::Mine => 42.,
        };
        Self {
            p,
            r,
            kind,
            t: kind.windup(),
        }
    }
}
impl Enemy {
    pub fn rush_speed(&self) -> f32 {
        if self.k >= FIRST_BOSS {
            395.
        } else {
            304.
        }
    }
    pub fn volley_period(&self) -> f32 {
        if self.hp < self.max * 0.48 {
            1.17
        } else {
            1.92
        }
    }
    pub fn barrels(&self) -> usize {
        match self.k {
            9 if self.elite => 3,
            9 => 1,
            13 => 10,
            14 => 15,
            _ => 18,
        }
    }
    pub fn spread(&self, b: usize) -> f32 {
        (b as f32 - (self.barrels() - 1) as f32 * 0.5) * 0.18
    }
}
pub const RUSH_TIME: f32 = 0.42;
pub const RUSH_LOCK: f32 = 0.65;
pub const SIGHT_LOCK: f32 = 0.55;
pub struct Run {
    pub risk: bool,
    pub jobs: i32,
    pub cores: [bool; CORES.len()],
    pub drone_cd: f32,
    pub attacks: u32,
    pub hero: usize,
    pub mode: usize,
    pub wave: usize,
    pub phase: Phase,
    pub seed: u64,
    pub daily: bool,
    pub p: Vec2,
    pub face: f32,
    pub walk: f32,
    pub to: Vec2,
    pub dash: f32,
    pub cool: f32,
    pub inv: f32,
    pub red: f32,
    pub shake: f32,
    pub freeze: f32,
    pub hp: f32,
    pub max: f32,
    pub speed: f32,
    pub armor: f32,
    pub power: f32,
    pub blade: f32,
    pub gun: f32,
    pub rate: f32,
    pub crit: f32,
    pub multi: f32,
    pub range: f32,
    pub magnet: f32,
    pub regen: f32,
    pub dash_time: f32,
    pub gain: f32,
    pub income: i32,
    pub charge: f32,
    pub bloom: f32,
    pub timer: f32,
    pub transition: u16,
    pub opening_kills: i32,
    pub opening_cash: i32,
    pub spawn: f32,
    pub hazard: f32,
    pub kills: i32,
    pub close: i32,
    pub money: i32,
    pub xp: i32,
    pub level: i32,
    pub taps: i32,
    pub damage: i32,
    damage_fraction: f32,
    pub rigs: Vec<Slot>,
    pub mods: [usize; MODS.len()],
    pub cyber: [bool; CYBER.len()],
    pub used: bool,
    pub cards: [Offer; 4],
    pub rolls: i32,
    pub choices: [usize; 3],
    pub enemies: Vec<Enemy>,
    pub shots: Vec<Shot>,
    pub drops: Vec<Drop>,
    pub fx: Vec<Effect>,
    pub zones: Vec<Zone>,
    pub tap: Vec2,
    pub held: f32,
    pub sfx: SoundEvents,
    pub rng: Rng,
    vis: Rng,
    seq: usize,
}
impl Run {
    pub fn new(hero: usize, mode: usize, chip: usize, seed: u64, daily: bool) -> Self {
        let mut s = Self {
            risk: false,
            jobs: 0,
            cores: [false; CORES.len()],
            drone_cd: 0.,
            attacks: 0,
            hero,
            mode,
            seed,
            daily,
            wave: 1,
            phase: Phase::Ready,
            p: MID,
            face: 1.,
            walk: 0.,
            to: Vec2::X,
            dash: 0.,
            cool: 0.,
            inv: 0.,
            red: 0.,
            shake: 0.,
            freeze: 0.,
            hp: 95.,
            max: 95.,
            speed: 116.,
            armor: 0.,
            power: 1.,
            blade: 1.,
            gun: 1.,
            rate: 1.,
            crit: 0.06,
            multi: 2.,
            range: 1.,
            magnet: 52.,
            regen: 0.,
            dash_time: 1.65,
            gain: 1.,
            income: 0,
            charge: 35.,
            bloom: 0.,
            timer: 0.,
            transition: 0,
            opening_cash: 0,
            opening_kills: 0,
            spawn: 0.,
            hazard: 6.,
            kills: 0,
            close: 0,
            money: 8,
            xp: 0,
            level: 1,
            taps: 0,
            damage: 0,
            damage_fraction: 0.,
            rigs: Vec::with_capacity(RIG_SLOTS),
            mods: [0; MODS.len()],
            cyber: [false; CYBER.len()],
            used: false,
            cards: [EMPTY; 4],
            rolls: 0,
            choices: [0; 3],
            enemies: Vec::with_capacity(128),
            shots: Vec::with_capacity(192),
            drops: Vec::with_capacity(256),
            fx: Vec::with_capacity(640),
            zones: Vec::with_capacity(12),
            tap: MID,
            held: 0.,
            sfx: SoundEvents::default(),
            rng: Rng(seed),
            vis: Rng(seed),
            seq: 0,
        };
        s.equip(START[hero]);
        match hero {
            0 => {
                s.equip(arm_id::MOON_EDGE);
                s.power -= 0.15
            }
            1 => s.blade += 0.35,
            2 => {
                s.gun += 0.10;
                s.max -= 15.;
                s.speed *= 1.2
            }
            3 => {
                s.max += 45.;
                s.armor += 4.;
                s.speed *= 0.85
            }
            4 => {
                s.crit += 0.23;
                s.max -= 12.;
                s.multi = 2.45
            }
            _ => {
                s.gain += 0.65;
                s.power -= 0.15
            }
        }
        match chip {
            0 => s.max += 12.,
            1 => s.speed *= 1.12,
            2 => s.crit += 0.1,
            3 => s.money += 32,
            4 => s.dash_time *= 0.75,
            _ => s.power += 0.18,
        }
        s.hp = s.max;
        s.begin();
        s
    }
    pub fn mixed(&self) -> bool {
        self.rigs.iter().any(|x| melee(x.k)) && self.rigs.iter().any(|x| !melee(x.k))
    }
    pub fn focus(&self) -> bool {
        self.rigs.len() >= 3 && self.rigs.iter().all(|r| !melee(r.k))
    }
    pub fn contract(&self, wave: usize) -> usize {
        Rng(self.seed ^ (wave as u64 * 133731)).roll(RISKS.len())
    }
    pub fn active(&self, k: usize) -> bool {
        self.risk && self.contract(self.wave) == k
    }
    pub fn score(&self) -> i32 {
        (self.jobs * 850
            + self.kills * 10
            + self.wave as i32 * 350
            + self.taps * 225
            + self.money
            + if self.phase == Phase::Won { 5000 } else { 0 })
            * (1 + self.mode as i32)
    }
    pub fn reward(&self) -> i32 {
        (self.wave as i32 - 1
            + self.jobs
            + self.kills / 180
            + if self.phase == Phase::Won { 5 } else { 0 })
            * (self.mode as i32 + 1)
    }
    pub fn drone(&self) -> Vec2 {
        self.p + dir(self.timer * 2.) * 32.
    }
    /// Advance exactly one simulation tick, including countdown and recap clocks.
    pub fn tick(&mut self, input: Input) {
        let dt = STEP;
        if self.phase != Phase::Fight {
            self.transition_tick(dt, input.walk);
            return;
        }
        if self.freeze > 0. {
            self.freeze -= dt;
            return;
        }
        let old_left = (self.duration() - self.timer).ceil();
        self.timer += dt;
        let left = (self.duration() - self.timer).ceil();
        if old_left > left && (1.0..=3.0).contains(&left) {
            self.sfx.play(Cue::Count);
        }
        self.inv -= dt;
        self.cool -= dt;
        self.dash -= dt;
        self.bloom -= dt;
        self.red -= dt;
        self.shake = (self.shake - dt * 17.).max(0.);
        self.animate_fx(dt);
        self.hp = (self.hp + dt * self.regen).min(self.max);
        self.update_runner(dt, &input);
        self.spawns(dt);
        self.attack(dt, input.aim);
        pose::pose(&mut self.rigs, self.timer);
        self.bullets(dt);
        self.ai(dt);
        if self.phase == Phase::Down {
            return;
        }
        self.collect(dt);
        if self.timer >= self.duration() && !self.live_boss() {
            self.clear_wave();
        } else if self.xp >= self.need() {
            self.draft()
        }
    }

    pub fn bloom_duration(&self) -> f32 {
        if self.cyber[Cyber::LimitBreak as usize] {
            7.
        } else {
            4.
        }
    }

    fn update_runner(&mut self, dt: f32, input: &Input) {
        if input.bloom && self.charge >= 100. && !self.active(3) {
            self.bloom = self.bloom_duration();
            self.charge = 0.;
            self.shake = 5.;
            self.shots.retain(|s| s.k != HOSTILE_SHOT);
            self.nova(
                self.p,
                162.,
                (69. + self.wave as f32 * 4.) * if self.cores[3] { 3. } else { 1. },
                PINK,
            );
            if self.cores[3] {
                for e in &mut self.enemies {
                    e.chill = 4.;
                }
            }
            self.sfx.play(Cue::Bloom);
            if self.hero == 5 {
                self.hp = (self.hp + self.max * 0.20).min(self.max)
            }
        }
        let walk = input.walk.normalize_or_zero();
        if input.dash && self.cool <= 0. {
            self.to = if walk == Vec2::ZERO {
                vec2(self.face, 0.)
            } else {
                walk
            };
            self.dash = 0.145;
            self.cool = self.dash_time;
            self.inv = self.inv.max(0.32);
            self.sfx.play(Cue::Dash);
            if self.cyber[Cyber::HotSwap as usize] {
                for a in &mut self.rigs {
                    a.cd = 0.
                }
            }
            if self.cyber[Cyber::Dynamo as usize] {
                self.charge = (self.charge + 15.).min(100.)
            }
            if self.cyber[Cyber::GhostStep as usize] {
                for j in 0..8 {
                    self.shots.push(Shot {
                        source: 0,
                        p: self.p,
                        v: dir(j as f32 * PI / 4.) * 255.,
                        k: arm_id::COLD_SNAP,
                        dmg: 27.,
                        ttl: 0.69,
                        pierce: 1,
                        last: 0,
                        back: false,
                        age: 0.,
                    })
                }
            }
        }
        if self.dash > 0. {
            self.effect(6, self.p, Vec2::ZERO, CY, 1., self.face, 0.18, 0);
            if self.cores[0] && self.dash <= dt {
                self.nova(self.p, 90., 90., OR);
                self.shake = 4.;
            }
            if self.hero == 3 && self.dash <= dt {
                self.nova(self.p, 87., 76., OR);
                self.shake = 4.;
            }
        }
        self.move_runner(dt, walk);
        if self.timer > 4. && self.held < 1. && self.tap.distance(self.p) < 29. {
            self.held += dt / 1.65;
            if self.held >= 1. {
                self.taps += 1;
                self.money += 13;
                self.charge = (self.charge
                    + if self.cyber[Cyber::Relay as usize] {
                        100.
                    } else {
                        32.
                    })
                .min(100.);
                self.hp = (self.hp + 7.).min(self.max);
                self.nova(self.tap, 100., 75., GOLD);
                self.sfx.play(Cue::Reward)
            }
        }
    }

    fn move_runner(&mut self, dt: f32, walk: Vec2) {
        if walk.x.abs() > 0.01 {
            self.face = walk.x.signum()
        }
        let velocity = if self.dash > 0. {
            self.to * 510.
        } else {
            walk * self.speed
        };
        self.walk += dt * walk.length() * 17.;
        self.p = clamp(self.p + velocity * dt);
    }
    fn animate_fx(&mut self, dt: f32) {
        self.fx.retain_mut(|e| {
            e.t -= dt;
            if e.k == 0 || e.k == 2 {
                e.p += e.v * dt;
                e.v *= (-dt * if e.k == 0 { 5. } else { 1. }).exp()
            }
            e.t > 0.
        });
    }
}
