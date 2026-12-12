//! Duplicate requests coalesce until the next rendered frame. Weapon slots
//! follow the catalog independently of the fixed effects and music bank.
use crate::data::WEAPON_COUNT;

#[derive(Clone, Copy)]
#[repr(usize)]
pub enum Cue {
    Critical,
    Blast,
    Contact,
    Drone,
    Kill,
    Hurt,
    Pickup,
    Bloom,
    Reward,
    Dash,
    Launch,
    Menu,
    // Slots 12..15 hold continuously playing stems.
    Count = 15,
    Clear,
    Defeat,
}
pub const BANK_SIZE: usize = Cue::Defeat as usize + 1;
pub struct SoundEvents {
    pub(crate) effects: [bool; BANK_SIZE],
    pub(crate) attacks: [bool; WEAPON_COUNT],
}
impl Default for SoundEvents {
    fn default() -> Self {
        Self {
            effects: [false; BANK_SIZE],
            attacks: [false; WEAPON_COUNT],
        }
    }
}
impl SoundEvents {
    pub fn play(&mut self, cue: Cue) {
        self.effects[cue as usize] = true
    }
    pub(super) fn fire(&mut self, weapon: usize) {
        self.attacks[weapon] = true
    }
}

#[test]
fn attacks_and_cues_coalesce_and_drain_independently() {
    let mut events = SoundEvents::default();
    events.play(Cue::Defeat);
    for id in 0..WEAPON_COUNT {
        events.fire(id);
        events.fire(id);
    }
    let pending = std::mem::take(&mut events);
    assert!(pending.attacks.iter().all(|&on| on));
    assert!(pending.effects[Cue::Defeat as usize]);
    assert_eq!(pending.effects.iter().filter(|&&on| on).count(), 1);
    assert!(!events.effects.contains(&true) && !events.attacks.contains(&true));
}
