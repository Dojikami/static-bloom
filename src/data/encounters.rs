//! One row per wave in play order. Area and boss IDs reference the art catalog.
pub const SPAWN_LIMIT: usize = 115;
pub const FIRST_BOSS: usize = 13;
pub const FIRST_ENEMY: usize = 6;
pub struct Wave {
    pub name: &'static str,
    pub seconds: f32,
    pub area: usize,
    pub pack: usize,
    pub boss: Option<usize>,
    pub core_start: Option<usize>,
    pub hazard_period: f32,
    pub hazards: Pattern,
}
#[derive(Clone, Copy)]
pub enum Pattern {
    Off,
    Rails(usize),
    Strikes,
}
use Pattern::*;
pub const WAVES: &[Wave] = &[
    Wave {
        name: "FIRST CONTACT",
        seconds: 34.,
        area: 0,
        pack: 1,
        boss: None,
        core_start: None,
        hazard_period: 5.5,
        hazards: Off,
    },
    Wave {
        name: "HOUND PATROL",
        seconds: 36.,
        area: 0,
        pack: 1,
        boss: None,
        core_start: None,
        hazard_period: 5.5,
        hazards: Off,
    },
    Wave {
        name: "REDLINE",
        seconds: 38.,
        area: 0,
        pack: 1,
        boss: None,
        core_start: None,
        hazard_period: 5.5,
        hazards: Rails(1),
    },
    Wave {
        name: "THE GATE",
        seconds: 40.,
        area: 0,
        pack: 2,
        boss: Some(13),
        core_start: Some(0),
        hazard_period: 5.5,
        hazards: Strikes,
    },
    Wave {
        name: "CROSSHAIR",
        seconds: 42.,
        area: 1,
        pack: 2,
        boss: None,
        core_start: None,
        hazard_period: 5.5,
        hazards: Strikes,
    },
    Wave {
        name: "SWARM",
        seconds: 44.,
        area: 1,
        pack: 3,
        boss: None,
        core_start: None,
        hazard_period: 5.5,
        hazards: Strikes,
    },
    Wave {
        name: "BLACK RAIN",
        seconds: 46.,
        area: 1,
        pack: 2,
        boss: None,
        core_start: None,
        hazard_period: 3.1,
        hazards: Strikes,
    },
    Wave {
        name: "HIGH CHOIR",
        seconds: 48.,
        area: 1,
        pack: 3,
        boss: Some(14),
        core_start: Some(3),
        hazard_period: 5.5,
        hazards: Strikes,
    },
    Wave {
        name: "LOCKDOWN",
        seconds: 50.,
        area: 2,
        pack: 3,
        boss: None,
        core_start: None,
        hazard_period: 5.5,
        hazards: Rails(1),
    },
    Wave {
        name: "KILL GRID",
        seconds: 52.,
        area: 2,
        pack: 3,
        boss: None,
        core_start: None,
        hazard_period: 3.1,
        hazards: Rails(2),
    },
    Wave {
        name: "OVERRUN",
        seconds: 54.,
        area: 2,
        pack: 4,
        boss: None,
        core_start: None,
        hazard_period: 3.1,
        hazards: Rails(2),
    },
    Wave {
        name: "CROWN FALL",
        seconds: 56.,
        area: 2,
        pack: 4,
        boss: Some(15),
        core_start: None,
        hazard_period: 3.1,
        hazards: Rails(2),
    },
];
pub const FINAL_WAVE: usize = WAVES.len();
pub struct EnemyStats {
    pub hp: f32,
    pub radius: f32,
    pub speed: f32,
}
// Indexed by sprite ID minus FIRST_ENEMY. Base values precede difficulty and elite scaling.
pub const ENEMIES: &[EnemyStats] = &[
    // Wisp
    EnemyStats {
        hp: 13.,
        radius: 7.,
        speed: 34.,
    },
    // Hound
    EnemyStats {
        hp: 16.,
        radius: 8.,
        speed: 73.,
    },
    // Titan
    EnemyStats {
        hp: 58.,
        radius: 12.,
        speed: 27.,
    },
    // Specter
    EnemyStats {
        hp: 24.,
        radius: 9.,
        speed: 30.,
    },
    // Tick
    EnemyStats {
        hp: 22.,
        radius: 8.,
        speed: 58.,
    },
    // Shinobi
    EnemyStats {
        hp: 37.,
        radius: 9.,
        speed: 52.,
    },
    // Medic
    EnemyStats {
        hp: 33.,
        radius: 9.,
        speed: 25.,
    },
    // Gatekeeper
    EnemyStats {
        hp: 1450.,
        radius: 22.,
        speed: 36.,
    },
    // Seraph
    EnemyStats {
        hp: 6650.,
        radius: 23.,
        speed: 42.,
    },
    // Regent
    EnemyStats {
        hp: 15800.,
        radius: 24.,
        speed: 40.,
    },
];
