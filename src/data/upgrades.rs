//! Build display data and gameplay keys from the same ordered catalog.
//! These indices only live for the duration of a run.
macro_rules! upgrades {
    ($kind:ident, $list:ident, $row:ty, { $($id:ident => $text:expr,)+ }) => {
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        pub enum $kind { $($id,)+ }
        impl $kind {pub const ALL: &'static [Self] = &[$(Self::$id,)+];}
        pub const $list: &[$row] = &[$($text,)+];
    }
}
upgrades!(Augment, MODS, (&str, &str), {
    Power => ("POWER", "+14% all damage"),
    Accelerator => ("ACCELERATOR", "+14% attack rate"),
    Vitals => ("VITALS", "+22 max HP / heal 22"),
    Plating => ("PLATING", "+3 armor"),
    Reflex => ("REFLEX", "+9% critical chance"),
    Skates => ("SKATES", "+10% move speed"),
    Monowire => ("MONOWIRE", "+26% melee power"),
    Caliber => ("CALIBER", "+24% ranged power"),
    Optics => ("OPTICS", "+16% reach"),
    Vacuum => ("VACUUM", "+42 pickup range"),
    MedGel => ("MED GEL", "Heal 1 HP every 2s"),
    Sink => ("SINK", "-14% dash cooldown"),
    Voltage => ("VOLTAGE", "+30% Bloom gain"),
    Exploit => ("EXPLOIT", "+45% crit damage"),
    Broker => ("BROKER", "+12 cash per wave"),
    GlassHeart => ("GLASS HEART", "+30% power / -12 HP"),
    Fortress => ("FORTRESS", "+6 armor / -6% speed"),
    Predator => ("PREDATOR", "+18% rate / +4% crit"),
});
upgrades!(Cyber, CYBER, (&str, &str, &str), {
    BloodLoop => ("BLOOD LOOP", "Every 8 close kills", "heal 5 HP"),
    GhostStep => ("GHOST STEP", "Dashing releases", "eight ice shards"),
    ForkBomb => ("FORK BOMB", "Critical hits arc", "to a nearby foe"),
    ThornMail => ("THORN MAIL", "When hurt, burst", "for 90 damage"),
    TwinCore => ("TWIN CORE", "Mixed rig boosts", "all damage by 30%"),
    RedShift => ("RED SHIFT", "Below half HP", "attack 60% faster"),
    HotSwap => ("HOT SWAP", "Dash resets all", "attack timers"),
    Scrapper => ("SCRAPPER", "Kills may drop", "a healing cell"),
    AcidRain => ("ACID RAIN", "Toxin spreads on", "death and slows"),
    Parasite => ("PARASITE", "Bleed or toxin", "on every crit"),
    RazorWind => ("RAZOR WIND", "Slashes erase", "nearby bullets"),
    Backspin => ("BACKSPIN", "Ranged shots", "pierce +2 foes"),
    LimitBreak => ("LIMIT BREAK", "Bloom lasts 3s", "longer"),
    Relay => ("RELAY", "Tap payouts give", "a full Bloom"),
    BlackIce => ("BLACK ICE", "Deal +60% damage", "to slowed targets"),
    LifeInsurance => ("LIFE INSURANCE", "Revive once", "with 50% HP"),
    Aftershock => ("AFTERSHOCK", "Every 10th kill", "explodes"),
    DeadEye => ("DEAD EYE", "Beyond 120 range", "deal +50% damage"),
    Dynamo => ("DYNAMO", "Every dash adds", "15% Bloom"),
    WildCard => ("WILD CARD", "Crits deal double", "inside 75 range"),
});
