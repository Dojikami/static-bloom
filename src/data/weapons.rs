//! Each row binds attack geometry, tuning, animation and a synthesized voice.
use super::*;
use std::f32::consts::PI;
#[derive(Clone, Copy)]
pub enum Attack {
    Sweep(f32),
    Chain,
    Volley {
        count: usize,
        spread: f32,
        speed: f32,
        pierce: usize,
    },
}
const fn volley(count: usize, spread: f32, speed: f32, pierce: usize) -> Attack {
    Attack::Volley {
        count,
        spread,
        speed,
        pierce,
    }
}
#[derive(Clone, Copy)]
pub(crate) enum Voice {
    Sunspot,
    Buckshot,
    LiveWire,
    Longshot,
    Firework,
    Needler,
    MoonEdge,
    RedThread,
    FaultLine,
    Lancer,
    Halo,
    Riptide,
    Sting,
    ColdSnap,
    Critical,
    Blast,
    Contact,
    Drone,
}
pub struct Arm {
    pub name: &'static str,
    pub desc: &'static str,
    pub dmg: f32,
    pub cd: f32,
    pub reach: f32,
    pub c: u32,
    pub attack: Attack,
    pub animation: f32,
    pub(crate) voice: Voice,
    pub(crate) gain: f32,
}
// Generate the indices together with the rows. No parallel numbering in
// rendering, combat or runner loadouts. These IDs are not stored in saves.
macro_rules! armory {
    ($($key:ident => $entry:expr,)+) => {
        pub const ARMS: &[Arm] = &[$($entry,)+];
        pub mod arm_id {
            armory!(@index 0; $($key,)+);
        }
    };
    (@index $index:expr; $key:ident, $($rest:ident,)*) => {
        pub const $key: usize = $index;
        armory!(@index ($index + 1); $($rest,)*);
    };
    (@index $index:expr;) => {};
}

armory! {
    SUNSPOT => Arm {
        name: "SUNSPOT",
        desc: "Quick double tap",
        dmg: 13.,
        cd: 0.43,
        reach: 220.,
        c: GOLD,
        attack: volley(2, 0.044, 420., 1),
        animation: 0.21,
        voice: Voice::Sunspot,
        gain: 0.72,
    },
    BUCKSHOT => Arm {
        name: "BUCKSHOT",
        desc: "Five pellet fan",
        dmg: 16.,
        cd: 0.74,
        reach: 130.,
        c: OR,
        attack: volley(5, 0.125, 380., 0),
        animation: 0.33,
        voice: Voice::Buckshot,
        gain: 0.94,
    },
    LIVE_WIRE => Arm {
        name: "LIVE WIRE",
        desc: "Chain lightning",
        dmg: 22.,
        cd: 0.46,
        reach: 165.,
        c: CY,
        attack: Attack::Chain,
        animation: 0.24,
        voice: Voice::LiveWire,
        gain: 0.68,
    },
    LONGSHOT => Arm {
        name: "LONGSHOT",
        desc: "Piercing rail",
        dmg: 66.,
        cd: 0.97,
        reach: 370.,
        c: PUR,
        attack: volley(1, 0., 680., 99),
        animation: 0.37,
        voice: Voice::Longshot,
        gain: 0.89,
    },
    FIREWORK => Arm {
        name: "FIREWORK",
        desc: "Blast on impact",
        dmg: 45.,
        cd: 1.0,
        reach: 260.,
        c: RED,
        attack: volley(1, 0., 235., 0),
        animation: 0.34,
        voice: Voice::Firework,
        gain: 0.82,
    },
    NEEDLER => Arm {
        name: "NEEDLER",
        desc: "Rapid toxic fire",
        dmg: 8.,
        cd: 0.15,
        reach: 185.,
        c: GREEN,
        attack: volley(1, 0., 420., 0),
        animation: 0.13,
        voice: Voice::Needler,
        gain: 0.46,
    },
    MOON_EDGE => Arm {
        name: "MOON EDGE",
        desc: "Wide arc slash",
        dmg: 28.,
        cd: 0.55,
        reach: 64.,
        c: CY,
        attack: Attack::Sweep(1.94),
        animation: 0.27,
        voice: Voice::MoonEdge,
        gain: 0.85,
    },
    RED_THREAD => Arm {
        name: "RED THREAD",
        desc: "Bleeding flurry",
        dmg: 13.,
        cd: 0.24,
        reach: 49.,
        c: RED,
        attack: Attack::Sweep(1.35),
        animation: 0.18,
        voice: Voice::RedThread,
        gain: 0.64,
    },
    FAULT_LINE => Arm {
        name: "FAULT LINE",
        desc: "Crushing shockwave",
        dmg: 45.,
        cd: 0.98,
        reach: 64.,
        c: OR,
        attack: Attack::Sweep(PI),
        animation: 0.41,
        voice: Voice::FaultLine,
        gain: 0.98,
    },
    LANCER => Arm {
        name: "LANCER",
        desc: "Long line thrust",
        dmg: 31.,
        cd: 0.53,
        reach: 110.,
        c: ICE,
        attack: Attack::Sweep(0.24),
        animation: 0.26,
        voice: Voice::Lancer,
        gain: 0.79,
    },
    HALO => Arm {
        name: "HALO",
        desc: "360 pulse / slow",
        dmg: 21.,
        cd: 0.74,
        reach: 78.,
        c: PUR,
        attack: Attack::Sweep(PI),
        animation: 0.39,
        voice: Voice::Halo,
        gain: 0.76,
    },
    RIPTIDE => Arm {
        name: "RIPTIDE",
        desc: "Returning disc",
        dmg: 26.,
        cd: 0.74,
        reach: 185.,
        c: PINK,
        attack: volley(1, 0., 285., 99),
        animation: 0.24,
        voice: Voice::Riptide,
        gain: 0.71,
    },
    STING => Arm {
        name: "STING",
        desc: "Venomous sweep",
        dmg: 21.,
        cd: 0.48,
        reach: 67.,
        c: GREEN,
        attack: Attack::Sweep(1.35),
        animation: 0.26,
        voice: Voice::Sting,
        gain: 0.72,
    },
    COLD_SNAP => Arm {
        name: "COLD SNAP",
        desc: "Three ice shards",
        dmg: 16.,
        cd: 0.62,
        reach: 190.,
        c: ICE,
        attack: volley(3, 0.16, 345., 1),
        animation: 0.26,
        voice: Voice::ColdSnap,
        gain: 0.7,
    },
}
pub const WEAPON_COUNT: usize = ARMS.len();

pub fn animation_time(k: usize) -> f32 {
    ARMS[k].animation
}
pub fn melee(k: usize) -> bool {
    ARMS.get(k)
        .is_some_and(|a| matches!(a.attack, Attack::Sweep(_)))
}
