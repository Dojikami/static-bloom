//! Inventory, prices, level drafts and core choices.
use super::*;

impl Run {
    pub fn need(&self) -> i32 {
        10 + self.level * (15 + self.mode as i32)
    }
    pub fn core(&mut self, i: usize) {
        let Some(first) = self.encounter().core_start else {
            return;
        };
        if self.phase != Phase::Core || i >= 3 {
            return;
        }
        let k = first + i;
        self.cores[k] = true;
        match k {
            0 => self.dash_time *= 1.2,
            1 => self.max = (self.max - 12.).max(12.),
            2 => {
                self.armor += 3.;
                self.power -= 0.12
            }
            3 => self.gain *= 0.75,
            4 => self.rate -= 0.15,
            _ => {
                self.power += 0.60;
                self.crit += 0.12;
                self.max = (self.max * 0.7).ceil()
            }
        }
        self.hp = self.hp.min(self.max);
        self.phase = Phase::Market;
        self.sfx.play(Cue::Reward)
    }
    pub fn equip(&mut self, k: usize) -> bool {
        if k >= CYBER_START + CYBER.len() {
            return false;
        }
        if k < WEAPON_COUNT {
            if let Some(a) = self.rigs.iter_mut().find(|x| x.k == k) {
                if a.tier >= MAX_TIER {
                    return false;
                }
                a.tier += 1
            } else if self.rigs.len() < RIG_SLOTS {
                self.rigs.push(Slot {
                    k,
                    tier: 1,
                    ..Default::default()
                })
            } else {
                return false;
            }
        } else if k < CYBER_START {
            let i = k - WEAPON_COUNT;
            self.mods[i] += 1;
            match Augment::ALL[i] {
                Augment::Power => self.power += 0.14,
                Augment::Accelerator => self.rate += 0.14,
                Augment::Vitals => {
                    self.max += 22.;
                    self.hp += 22.
                }
                Augment::Plating => self.armor += 3.,
                Augment::Reflex => self.crit += 0.09,
                Augment::Skates => self.speed += 11.6,
                Augment::Monowire => self.blade += 0.26,
                Augment::Caliber => self.gun += 0.24,
                Augment::Optics => self.range += 0.16,
                Augment::Vacuum => self.magnet += 42.,
                Augment::MedGel => self.regen += 0.5,
                Augment::Sink => self.dash_time *= 0.86,
                Augment::Voltage => self.gain += 0.3,
                Augment::Exploit => self.multi += 0.45,
                Augment::Broker => self.income += 12,
                Augment::GlassHeart => {
                    self.power += 0.3;
                    self.max = (self.max - 12.).max(10.);
                    self.hp = self.hp.min(self.max)
                }
                Augment::Fortress => {
                    self.armor += 6.;
                    self.speed = (self.speed - 7.).max(70.)
                }
                Augment::Predator => {
                    self.rate += 0.18;
                    self.crit += 0.04
                }
            }
        } else {
            if self.cyber[k - CYBER_START] {
                return false;
            }
            self.cyber[k - CYBER_START] = true
        }
        true
    }
    pub fn buy(&mut self, i: usize) -> bool {
        let Some(&o) = self.cards.get(i) else {
            return false;
        };
        if o.id == EMPTY.id || o.cost > self.money || !self.equip(o.id) {
            return false;
        }
        self.money -= o.cost;
        self.cards[i] = EMPTY;
        true
    }
    pub fn sell(&mut self, i: usize) {
        if self.rigs.len() > 1 && i < self.rigs.len() {
            self.money += self.rigs.remove(i).sell_price()
        }
    }
    pub fn price(&self) -> i32 {
        6 + self.rolls * 5
    }
    pub fn roll(&mut self, free: bool) {
        if !free {
            if self.money < self.price() {
                return;
            }
            self.money -= self.price();
            self.rolls += 1
        }
        for (i, price) in SHOP_PRICES.into_iter().enumerate() {
            if self.cards[i].lock
                && self.cards[i].id != EMPTY.id
                && !(self.cards[i].id >= CYBER_START && self.cyber[self.cards[i].id - CYBER_START])
            {
                continue;
            }
            let mut replacement = EMPTY;
            for _ in 0..80 {
                let id = match i {
                    0 if self.rng.roll(4) != 0 => self.rigs[self.rng.roll(self.rigs.len())].k,
                    0 | 1 => self.rng.roll(WEAPON_COUNT),
                    2 => WEAPON_COUNT + self.rng.roll(MODS.len()),
                    _ => CYBER_START + self.rng.roll(CYBER.len()),
                };
                if self.cards.iter().any(|o| o.id == id)
                    || self.rigs.iter().any(|a| a.k == id && a.tier >= MAX_TIER)
                    || id >= CYBER_START && self.cyber[id - CYBER_START]
                {
                    continue;
                }
                replacement = Offer {
                    id,
                    cost: price + self.wave as i32,
                    lock: false,
                };
                break;
            }
            // A pinned implant can be acquired in a level draft. Never keep a
            // stale offer if the last implant has been installed.
            if replacement.id == EMPTY.id && i == 3 {
                if let Some(index) = self.cyber.iter().position(|owned| !owned) {
                    replacement = Offer {
                        id: CYBER_START + index,
                        cost: price + self.wave as i32,
                        lock: false,
                    };
                }
            }
            if replacement.id != EMPTY.id || i == 3 {
                self.cards[i] = replacement;
            }
        }
    }
    pub(super) fn draft(&mut self) {
        self.phase = Phase::Level;
        self.sfx.play(Cue::Reward);
        for i in 0..self.choices.len() {
            let pool = if i == 2 && self.level % 3 == 0 && self.cyber.iter().any(|&x| !x) {
                CYBER_START..CYBER_START + CYBER.len()
            } else if i == 1 {
                WEAPON_COUNT..CYBER_START
            } else {
                WEAPON_COUNT..WEAPON_COUNT + BASIC_MODS
            };
            let eligible = |k: &usize| {
                !self.choices[..i].contains(k)
                    && (*k < CYBER_START || !self.cyber[*k - CYBER_START])
            };
            // Keep the seeded random stream stable in normal play, but bound
            // retries when the last available implant is hard to roll.
            self.choices[i] = (0..80)
                .map(|_| pool.start + self.rng.roll(pool.len()))
                .find(eligible)
                .or_else(|| pool.clone().find(eligible))
                .expect("valid draft pool");
        }
    }
    pub fn choose(&mut self, i: usize) {
        if self.phase != Phase::Level || i >= self.choices.len() || !self.equip(self.choices[i]) {
            return;
        }
        self.xp -= self.need();
        self.level += 1;
        if self.timer >= self.duration() && !self.live_boss() {
            self.open_shop()
        } else {
            self.phase = Phase::Fight;
            self.inv = self.inv.max(0.45)
        }
    }
    pub(super) fn open_shop(&mut self) {
        self.rolls = 0;
        self.roll(true);
        self.phase = if self.encounter().core_start.is_some() {
            Phase::Core
        } else {
            Phase::Market
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pinned_implant_earned_in_draft_is_retired() {
        let mut run = Run::new(0, 0, 0, 42, false);
        run.roll(true);
        let pinned = run.cards[3].id;
        run.cards[3].lock = true;
        for id in CYBER_START..CYBER_START + CYBER.len() {
            if id != pinned {
                assert!(run.equip(id));
            }
        }
        run.level = 3;
        run.timer = run.duration();
        run.xp = run.need();
        run.draft();
        assert_eq!(run.choices[2], pinned);
        run.choose(2);
        assert_eq!(run.cards[3].id, EMPTY.id);
        assert!(!run.cards[3].lock);
        assert!(!run.buy(3));
        assert!(!run.equip(pinned));
        assert!(!run.equip(EMPTY.id));
        run.level = 6;
        run.draft();
        assert!(run
            .choices
            .iter()
            .all(|&id| (WEAPON_COUNT..CYBER_START).contains(&id)));
    }

    #[test]
    fn an_upgrade_can_only_be_accepted_once() {
        let mut run = Run::new(0, 0, 0, 10, false);
        run.xp = run.need();
        run.draft();
        run.choose(usize::MAX);
        assert_eq!(run.phase, Phase::Level);
        run.choose(0);
        run.choose(0);
        assert_eq!((run.level, run.xp), (2, 0));
        assert_eq!(run.mods.iter().sum::<usize>(), 1);
    }
}
