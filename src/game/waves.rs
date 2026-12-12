//! Countdown, combat entry, recap, defeat and wave handoff.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AfterWave {
    Victory,
    Upgrade,
    Core,
    Market,
}

impl Run {
    pub fn after_wave(&self) -> AfterWave {
        if self.wave == FINAL_WAVE {
            AfterWave::Victory
        } else if self.xp >= self.need() {
            AfterWave::Upgrade
        } else if self.encounter().core_start.is_some() {
            AfterWave::Core
        } else {
            AfterWave::Market
        }
    }

    pub(super) fn clear_wave(&mut self) {
        self.phase = Phase::Clear;
        self.transition = 0;
        self.bloom = 0.;
        self.dash = 0.;
        self.freeze = 0.;
        self.red = 0.;
        self.shake = 0.;
        self.inv = 0.;
        self.zones.clear();
        self.sfx.play(Cue::Clear);
        self.burst(self.p, GOLD, 26);
        if self.risk {
            self.money += BOUNTY_CASH;
            self.jobs += 1;
            self.risk = false
        }
        self.money +=
            WAVE_CASH + self.income + self.drops.iter().filter(|x| !x.med).count() as i32 / 8;
        if self.wave < FINAL_WAVE {
            self.hp = (self.hp + self.max * WAVE_HEAL).min(self.max);
        }
    }

    pub fn encounter(&self) -> &'static Wave {
        &WAVES[self.wave - 1]
    }
    pub fn duration(&self) -> f32 {
        self.encounter().seconds
    }
    pub fn boss(&self) -> bool {
        self.encounter().boss.is_some()
    }
    pub fn live_boss(&self) -> bool {
        self.enemies.iter().any(|e| e.k >= FIRST_BOSS)
    }
    pub(super) fn begin(&mut self) {
        self.timer = 0.;
        self.held = 0.;
        self.p = MID;
        self.dash = 0.;
        self.cool = 0.;
        self.inv = 1.;
        self.bloom = 0.;
        self.hazard = 5.;
        self.spawn = 0.;
        self.phase = Phase::Ready;
        self.transition = 0;
        self.opening_kills = self.kills;
        self.opening_cash = self.money;
        self.shake = 0.;
        self.red = 0.;
        self.freeze = 0.;
        for arm in &mut self.rigs {
            arm.cd = 0.;
            arm.fire = 0.;
        }
        self.sfx.play(Cue::Count);
        self.tap = vec2(
            if self.rng.roll(2) == 0 { 152. } else { 488. },
            94. + self.rng.unit() * 170.,
        );
    }
    pub(super) fn launch(&mut self) {
        self.phase = Phase::Fight;
        self.transition = 0;
        if self.wave == 1 {
            for j in 0..5 {
                self.spawn_enemy(
                    if j == 1 { 7 } else { 6 },
                    MID + dir(j as f32 * TAU / 5.) * 130.,
                    false,
                )
            }
        }
        if let Some(boss) = self.encounter().boss {
            self.spawn_enemy(boss, vec2(320., 83.), false);
        }
        self.sfx.play(Cue::Launch);
        self.effect(1, self.p, Vec2::ZERO, CY, 56., 0., 0.4, 0);
    }
    pub fn next(&mut self) {
        if self.wave >= FINAL_WAVE {
            return;
        }
        self.wave += 1;
        self.begin()
    }
    pub(super) fn transition_tick(&mut self, dt: f32, walk: Vec2) {
        match self.phase {
            Phase::Ready => {
                self.move_runner(dt, walk.normalize_or_zero());
                self.transition += 1;
                pose::pose(
                    &mut self.rigs,
                    (self.transition as f32 - READY_FRAMES as f32) / TICKS_PER_SECOND as f32,
                );
                if self.transition >= READY_FRAMES {
                    self.launch()
                } else if self.transition.is_multiple_of(TICKS_PER_SECOND) {
                    self.sfx.play(Cue::Count)
                }
            }
            Phase::Clear => {
                if self.transition >= RECAP_SETTLED {
                    return;
                }
                self.transition += 1;
                for arm in &mut self.rigs {
                    arm.fire = (arm.fire - dt).max(0.);
                }
                pose::pose(
                    &mut self.rigs,
                    self.timer + self.transition as f32 / TICKS_PER_SECOND as f32,
                );
                self.animate_fx(dt);
                // An expanding pulse dissolves the field. Surviving enemies grant no kills.
                let radius = self.clear_radius();
                let mut i = 0;
                while i < self.enemies.len() {
                    if self.enemies[i].p.distance_squared(self.p) <= radius * radius {
                        let e = self.enemies.swap_remove(i);
                        self.burst(e.p, CY, 5);
                    } else {
                        i += 1
                    }
                }
                self.shots.retain(|b| b.p.distance(self.p) > radius);
                // The cash for leftover shards was settled once at time-out.
                self.drops.retain_mut(|x| {
                    x.age += dt;
                    x.p = x.p.lerp(self.p, (self.transition as f32 / 360.).min(1.));
                    x.p.distance_squared(self.p) > 25.
                });
            }
            Phase::Down => {
                self.transition += 1;
                self.animate_fx(dt * 0.38);
                self.shake = (self.shake - dt * 15.).max(0.);
                self.red = (self.red - dt * 0.45).max(0.);
                if self.transition >= DOWN_FRAMES {
                    self.phase = Phase::Lost
                }
            }
            _ => {}
        }
    }
    pub fn clear_radius(&self) -> f32 {
        self.transition as f32 * 17.
    }
    pub fn recap_ready(&self) -> bool {
        self.phase == Phase::Clear && self.transition >= RECAP_READY
    }
    pub fn confirm_clear(&mut self) {
        if !self.recap_ready() {
            return;
        }
        self.fx.clear();
        self.enemies.clear();
        self.shots.clear();
        self.drops.clear();
        self.transition = 0;
        self.sfx.play(Cue::Menu);
        match self.after_wave() {
            AfterWave::Victory => self.phase = Phase::Won,
            AfterWave::Upgrade => self.draft(),
            AfterWave::Core | AfterWave::Market => self.open_shop(),
        }
    }
}
