pub const INK: u32 = 0x060b19;
pub const ICE: u32 = 0xedfaff;
pub const DIM: u32 = 0x95abc8;
pub const GOLD: u32 = 0xffda40;
pub const CY: u32 = 0x42fff2;
pub const RED: u32 = 0xff4265;
pub const PINK: u32 = 0xff62cc;
pub const GREEN: u32 = 0x7bff95;
pub const PUR: u32 = 0xb88aff;
pub const OR: u32 = 0xff9247;
pub const NAMES: [&str; 16] = [
    "YUKI",
    "RONIN",
    "BYTE",
    "BRICK",
    "VEX",
    "ECHO",
    "WISP",
    "HOUND",
    "TITAN",
    "SPECTER",
    "TICK",
    "SHINOBI",
    "MEDIC",
    "GATEKEEPER",
    "SERAPH",
    "THE REGENT",
];
pub const COLORS: [u32; 16] = [
    GOLD, RED, CY, OR, PINK, ICE, RED, RED, OR, PUR, GREEN, RED, GREEN, OR, PUR, GOLD,
];
pub const ROLES: [(&str, &str, &str); 6] = [
    (
        "COURIER",
        "Dual start / -15% power",
        "Mix melee + ranged for +25% rate",
    ),
    (
        "EXILE",
        "+35% melee power and +10 reach",
        "Close kills cut dash cooldown",
    ),
    (
        "GHOST",
        "Ranged hits arc / +10% ranged",
        "-15 max HP / +20% move speed",
    ),
    (
        "BULWARK",
        "+45 HP / +4 armor / -15% speed",
        "Dash lands a seismic impact",
    ),
    (
        "GAMBLER",
        "+23% crit / +45% crit damage",
        "Crit can mint cash / -12 HP",
    ),
    (
        "ORACLE",
        "+65% Bloom gain / -15% power",
        "Bloom restores 20% health",
    ),
];
pub const START: [usize; 6] = [
    arm_id::SUNSPOT,
    arm_id::MOON_EDGE,
    arm_id::LIVE_WIRE,
    arm_id::FAULT_LINE,
    arm_id::BUCKSHOT,
    arm_id::HALO,
];
pub const CHIPS: [(&str, &str, i32); 6] = [
    ("SPROUT", "+12 MAX HP", 0),
    ("DRIFT", "+12% MOVE SPEED", 5),
    ("TALON", "+10% CRIT", 8),
    ("VAULT", "+32 STARTING CASH", 10),
    ("RIFT", "-25% DASH TIME", 12),
    ("FANG", "+18% POWER", 15),
];
pub const MODES: [&str; 3] = ["STREET", "OVERCLOCK", "FLATLINE"];
mod encounters;
pub use encounters::*;
pub const AREAS: [&str; 3] = ["SAKURA HEIGHTS", "ION EXCHANGE", "PALACE SPIRE"];
mod weapons;
pub use weapons::*;
mod upgrades;
pub use upgrades::*;
pub const RIG_SLOTS: usize = 4;
pub const MAX_TIER: usize = 4;
pub const SHOP_PRICES: [i32; 4] = [26, 24, 18, 37];
pub const SELL_PER_TIER: i32 = 12;
pub const BOUNTY_CASH: i32 = 20;
pub const WAVE_CASH: i32 = 15;
pub const WAVE_HEAL: f32 = 0.16;
// The first and third draft slots exclude the dual-stat augments.
pub const BASIC_MODS: usize = Augment::GlassHeart as usize;
const _: () = assert!(BASIC_MODS >= 3 && BASIC_MODS <= MODS.len());
impl Slot {
    pub fn sell_price(&self) -> i32 {
        self.tier as i32 * SELL_PER_TIER
    }
}
pub const CYBER_START: usize = WEAPON_COUNT + MODS.len();
#[derive(Clone, Copy, Default)]
pub struct Slot {
    pub k: usize,
    pub tier: usize,
    pub cd: f32,
    pub aim: f32,
    pub fire: f32,
    pub reverse: bool,
    pub orbit: f32,
    pub facing: f32,
    pub radius: f32,
}
#[derive(Clone, Copy)]
pub struct Offer {
    pub id: usize,
    pub cost: i32,
    pub lock: bool,
}
pub const EMPTY: Offer = Offer {
    id: usize::MAX,
    cost: 0,
    lock: false,
};
pub struct Rng(pub u64);
impl Rng {
    pub fn roll(&mut self, n: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 32) as usize) % n
    }
    pub fn unit(&mut self) -> f32 {
        self.roll(65536) as f32 / 65536.
    }
}
pub const COST: [i32; 6] = [0, 0, 0, 4, 8, 12];
pub const RISKS: [&str; 5] = [
    "ENEMY SPEED +30%",
    "TRIPLE LASERS",
    "TAKE +60% DAMAGE",
    "NO BLOOM",
    "EXTRA ELITES",
];
pub const CORES: [(&str, &str, &str, &str, u32); 6] = [
    (
        "RAMJET",
        "DASH ENDS IN A",
        "90 DAMAGE BLAST",
        "+20% DASH COOLDOWN",
        OR,
    ),
    (
        "FIREFLY",
        "GAIN A SEEKER DRONE",
        "WITH CHAIN LIGHTNING",
        "-12 MAX HP",
        CY,
    ),
    (
        "BLOOD TAX",
        "HEAL 4 EVERY 12 KILLS",
        "AND GAIN 3 ARMOR",
        "-12% POWER",
        RED,
    ),
    (
        "ICE AGE",
        "BLOOM ROOTS FOES",
        "AND TRIPLES ITS HIT",
        "-25% BLOOM GAIN",
        ICE,
    ),
    (
        "RECURSION",
        "REPEAT EVERY FIFTH",
        "ATTACK INSTANTLY",
        "-15% RATE",
        PINK,
    ),
    (
        "DEATH WISH",
        "+60% DAMAGE AND",
        "+12% CRIT CHANCE",
        "-30% MAX HP",
        GOLD,
    ),
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn campaign_references_valid_content() {
        assert_eq!(NAMES.len(), COLORS.len());
        assert_eq!(ROLES.len(), FIRST_ENEMY);
        assert_eq!(NAMES.len(), FIRST_ENEMY + ENEMIES.len());
        for wave in WAVES {
            assert!(wave.area < AREAS.len());
            assert!(wave.seconds.is_finite() && wave.seconds > 0.);
            if let Some(k) = wave.boss {
                assert!((FIRST_BOSS..NAMES.len()).contains(&k));
            }
            if let Some(i) = wave.core_start {
                assert!(wave.boss.is_some() && i + 3 <= CORES.len());
            }
        }
        assert!(WAVES.last().unwrap().core_start.is_none());
        assert!(ENEMIES
            .iter()
            .all(|e| e.hp > 0. && e.radius > 0. && e.speed > 0.));
    }
    #[test]
    fn weapon_catalog_is_playable() {
        assert!(START.iter().all(|&k| k < WEAPON_COUNT));
        for arm in ARMS {
            assert!(
                arm.dmg > 0.
                    && arm.cd > 0.
                    && arm.reach > 0.
                    && arm.animation > 0.
                    && arm.gain > 0.,
                "{}",
                arm.name
            );
            match arm.attack {
                Attack::Sweep(arc) => assert!(arc > 0. && arc <= std::f32::consts::PI),
                Attack::Volley { count, speed, .. } => assert!(count > 0 && speed > 0.),
                Attack::Chain => {}
            }
        }
    }
}
