//! Damage resolution, weapon attacks and projectile simulation.
use super::*;

impl Run {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn effect(
        &mut self,
        k: usize,
        p: Vec2,
        v: Vec2,
        c: u32,
        r: f32,
        a: f32,
        t: f32,
        n: i32,
    ) {
        self.fx.push(Effect {
            p,
            v,
            c,
            r,
            a,
            t,
            ttl: t,
            k,
            n,
        })
    }
    pub(super) fn burst(&mut self, p: Vec2, c: u32, count: usize) {
        for _ in 0..count {
            let v = dir(self.vis.unit() * TAU) * (25. + self.vis.unit() * 115.);
            let t = 0.1 + self.vis.unit() * 0.21;
            self.effect(0, p, v, c, 1., 0., t, 0)
        }
    }
    pub(super) fn hurt(&mut self, dmg: f32) {
        if self.inv > 0. {
            return;
        }
        self.hp -=
            (dmg * (if self.active(2) { 1.6 } else { 1. }) * (1. + self.mode as f32 * 0.32) * 20.
                / (20. + self.armor))
                .ceil();
        self.inv = 0.53;
        self.red = 0.26;
        self.shake = 4.;
        self.freeze = 0.046;
        self.sfx.play(Cue::Hurt);
        if self.cyber[Cyber::ThornMail as usize] {
            self.nova(self.p, 96., 90., RED)
        }
        if self.hp <= 0. {
            if self.cyber[Cyber::LifeInsurance as usize] && !self.used {
                self.used = true;
                self.hp = self.max * 0.5;
                self.inv = 2.;
                self.nova(self.p, 200., 120., ICE)
            } else {
                self.phase = Phase::Down;
                self.transition = 0;
                self.burst(self.p, RED, 35);
                self.sfx.play(Cue::Defeat);
            }
        }
    }
    fn nearest(&self, p: Vec2, r: f32, skip: usize) -> Option<usize> {
        self.enemies
            .iter()
            .enumerate()
            .filter(|(i, e)| *i != skip && e.age >= 0. && e.hp > 0. && e.p.distance(p) < r + e.r)
            .min_by_key(|(_, e)| (e.p.distance_squared(p) * 10.) as i32)
            .map(|(i, _)| i)
    }
    pub(super) fn nova(&mut self, p: Vec2, r: f32, d: f32, c: u32) {
        self.effect(1, p, Vec2::ZERO, c, r, 0., 0.31, 0);
        for j in 0..self.enemies.len() {
            if self.enemies[j].p.distance(p) < r + self.enemies[j].r {
                self.hit(j, d, INDIRECT_HIT, false)
            }
        }
    }
    fn hit(&mut self, j: usize, d: f32, k: usize, chain: bool) {
        let focus = self.focus();
        let e = &mut self.enemies[j];
        if e.age < 0. || e.hp <= 0. {
            return;
        }
        let p = e.p;
        let gap = p.distance(self.p);
        let crit = self.rng.unit() < self.crit;
        let mut damage = d * self.power;
        if focus && (e.elite || e.k >= FIRST_BOSS || gap > 95.) {
            damage *= 1.20;
        }
        if e.k >= FIRST_BOSS && e.age < 1.5 {
            damage *= 0.55
        }
        if self.cyber[Cyber::BlackIce as usize] && e.chill > 0. {
            damage *= 1.6
        }
        if self.cyber[Cyber::DeadEye as usize] && gap > 120. {
            damage *= 1.5
        }
        if crit {
            damage *= self.multi;
            if self.cyber[Cyber::WildCard as usize] && gap < 75. {
                damage *= 2.
            }
        }
        if k == arm_id::HALO || k == arm_id::COLD_SNAP {
            e.chill = 1.8
        }
        if k == arm_id::NEEDLER
            || k == arm_id::RED_THREAD
            || k == arm_id::STING
            || crit && self.cyber[Cyber::Parasite as usize]
        {
            e.toxic = 2.5;
            e.dot = e.dot.max(6. + damage * 0.35);
            if self.cyber[Cyber::AcidRain as usize] {
                e.chill = 2.5
            }
        }
        if e.k < FIRST_BOSS {
            e.push += (p - self.p).normalize_or_zero()
                * if melee(k) {
                    if k == arm_id::FAULT_LINE {
                        225.
                    } else {
                        57.
                    }
                } else {
                    14.
                }
        }
        e.hp -= damage;
        e.hit = 0.098;
        self.damage += damage.round() as i32;
        if crit && self.hero == 4 && self.rng.roll(20) == 0 {
            self.money += 1
        }
        let c = if crit {
            GOLD
        } else if k < WEAPON_COUNT {
            ARMS[k].c
        } else {
            CY
        };
        if self.fx.len() < 450 {
            if k < WEAPON_COUNT {
                let size = if crit
                    || matches!(k, arm_id::LONGSHOT | arm_id::FAULT_LINE | arm_id::LANCER)
                {
                    16.
                } else {
                    10.
                };
                self.effect(
                    7,
                    p,
                    Vec2::ZERO,
                    c,
                    size,
                    (p - self.p).to_angle(),
                    0.15,
                    k as i32,
                );
                if melee(k) {
                    self.sfx.play(Cue::Contact);
                } else if crit {
                    self.sfx.play(Cue::Critical);
                }
            }
            self.burst(p, c, if crit { 6 } else { 3 });
            let dx = self.vis.unit() * 45. - 22.;
            if let Some(n) = self
                .fx
                .iter_mut()
                .rev()
                .find(|n| n.k == 2 && n.t > 0.30 && n.p.distance(p - vec2(0., 9.)) < 14.)
            {
                n.n += damage.ceil() as i32;
                if crit {
                    n.r = 2.;
                    n.c = GOLD
                }
            } else {
                self.effect(
                    2,
                    p - vec2(0., 9.),
                    vec2(dx, -42.),
                    if crit { GOLD } else { ICE },
                    if crit { 2. } else { 1. },
                    0.,
                    0.44,
                    damage.ceil() as i32,
                )
            }
        }
        if chain
            && (k == arm_id::LIVE_WIRE
                || self.hero == 2 && !melee(k)
                || crit && self.cyber[Cyber::ForkBomb as usize])
        {
            let mut from = p;
            let mut last = j;
            for _ in 0..if k == arm_id::LIVE_WIRE {
                if self.hero == 2 {
                    4
                } else {
                    3
                }
            } else {
                1
            } {
                if let Some(next) = self.nearest(from, 92., last) {
                    let b = self.enemies[next].p;
                    self.effect(3, from, b, CY, 1., 0., 0.15, 0);
                    self.hit(next, d * 0.56, INDIRECT_HIT, false);
                    last = next;
                    from = b
                } else {
                    break;
                }
            }
        }
    }

    pub fn reach(&self, k: usize) -> f32 {
        ARMS[k].reach * self.range + if self.hero == 1 && melee(k) { 10. } else { 0. }
    }
    pub fn rate_factor(&self) -> f32 {
        self.rate
            + if self.mixed() && self.hero == 0 {
                0.25
            } else {
                0.
            }
            + if self.cyber[Cyber::RedShift as usize] && self.hp < self.max * 0.5 {
                0.6
            } else {
                0.
            }
            + if self.bloom > 0. { 0.65 } else { 0. }
    }
    pub fn base(&self, k: usize, tier: usize) -> f32 {
        ARMS[k].dmg
            * (1. + 0.46 * (tier as f32 - 1.))
            * (if melee(k) { self.blade } else { self.gun })
            * if self.mixed() && self.cyber[Cyber::TwinCore as usize] {
                1.3
            } else {
                1.
            }
    }
    pub(super) fn attack(&mut self, dt: f32, aim: Option<Vec2>) {
        let speed = self.rate_factor();
        if self.cores[1] {
            self.drone_cd -= dt;
            let from = self.drone();
            if self.drone_cd <= 0. {
                if let Some(j) = self.nearest(from, 188., usize::MAX) {
                    self.effect(3, from, self.enemies[j].p, CY, 1., 0., 0.15, 0);
                    self.hit(j, 37. * self.gun, arm_id::LIVE_WIRE, true);
                    self.sfx.play(Cue::Drone);
                    self.drone_cd = 0.93
                }
            }
        }
        for i in 0..self.rigs.len() {
            self.rigs[i].fire = (self.rigs[i].fire - dt).max(0.);
            self.rigs[i].cd -= dt * speed;
            let a = self.rigs[i];
            let k = a.k;

            let arm = &ARMS[k];
            let r = self.reach(k);
            let p = self.p;
            let target = if aim.is_some() && matches!(arm.attack, Attack::Volley { .. }) {
                aim
            } else {
                self.nearest(p, r, usize::MAX).map(|j| self.enemies[j].p)
            };
            let Some(pos) = target else { continue };
            let ang = (pos - p).to_angle();
            if a.fire <= 0. {
                self.rigs[i].aim = ang
            }
            if a.cd > 0. {
                continue;
            }
            let d = self.base(k, a.tier);
            self.attacks += 1;
            self.rigs[i].cd = if self.cores[4] && self.attacks.is_multiple_of(5) {
                0.08
            } else {
                arm.cd
            };
            self.rigs[i].fire = animation_time(k);
            self.rigs[i].reverse = !a.reverse;
            self.sfx.fire(k);
            self.rigs[i].aim = ang;
            match arm.attack {
                Attack::Sweep(arc) => {
                    self.effect(
                        4,
                        p,
                        vec2(arc, if a.reverse { 1. } else { -1. }),
                        arm.c,
                        r,
                        ang,
                        animation_time(k),
                        k as i32,
                    );
                    if self.cyber[Cyber::RazorWind as usize] {
                        self.shots
                            .retain(|s| s.k != HOSTILE_SHOT || s.p.distance(p) > r)
                    }
                    for j in 0..self.enemies.len() {
                        let e = &self.enemies[j];
                        let v = e.p - p;
                        if v.length() < r + e.r
                            && (v.length() < 18.
                                || v.normalize_or_zero().dot(dir(ang))
                                    >= (arc + e.r / v.length()).min(PI).cos())
                        {
                            self.hit(j, d, k, true)
                        }
                    }
                    self.shake = self
                        .shake
                        .max(if k == arm_id::FAULT_LINE { 2.6 } else { 0.85 });
                }
                Attack::Chain => {
                    if let Some(j) = self.nearest(p, r, usize::MAX) {
                        let tip = p + dir(ang) * self.enemies[j].p.distance(p).min(24.);
                        self.effect(3, tip, self.enemies[j].p, CY, 1., 0., 0.15, 0);
                        self.hit(j, d, k, true);
                    } else {
                        self.rigs[i].cd = 0.
                    }
                }
                Attack::Volley {
                    count,
                    spread,
                    speed,
                    pierce,
                } => {
                    for b in 0..count {
                        let v = dir(ang + (b as f32 - (count - 1) as f32 / 2.) * spread);
                        self.shots.push(Shot {
                            source: 0,
                            p: p + v * 8.,
                            v: v * speed,
                            k,
                            dmg: d,
                            ttl: r / speed,
                            pierce: if pierce == 99 {
                                pierce
                            } else {
                                pierce + 2 * self.cyber[Cyber::Backspin as usize] as usize
                            },
                            last: 0,
                            back: false,
                            age: 0.,
                        })
                    }

                    if k == arm_id::BUCKSHOT || k == arm_id::LONGSHOT {
                        self.shake = self.shake.max(1.5)
                    }
                    self.burst(p + dir(ang) * 18., arm.c, 4)
                }
            }
        }
    }
    pub(super) fn bullets(&mut self, dt: f32) {
        let mut i = 0;
        while i < self.shots.len() {
            let mut s = self.shots.swap_remove(i);
            let tick = if s.k == HOSTILE_SHOT && self.bloom > 0. {
                dt * 0.6
            } else {
                dt
            };
            if s.back {
                s.v = (self.p - s.p).normalize_or_zero() * 340.;
                if self.p.distance(s.p) < 10. {
                    continue;
                }
            }
            s.p += s.v * tick;
            s.ttl -= tick;
            s.age += tick;
            if s.k == HOSTILE_SHOT {
                if s.p.distance(self.p) < 9. {
                    let color = if self.inv > 0. { CY } else { RED };
                    self.effect(9, s.p, Vec2::ZERO, color, 0., s.v.to_angle(), 0.18, 0);
                    self.hurt(s.dmg);
                    continue;
                }
            } else {
                for j in 0..self.enemies.len() {
                    let e = &self.enemies[j];
                    if e.id == s.last
                        || e.age < 0.
                        || e.hp <= 0.
                        || e.p.distance(s.p) > e.r + if s.k == arm_id::RIPTIDE { 8. } else { 3. }
                    {
                        continue;
                    }
                    s.last = e.id;
                    if s.k != arm_id::FIREWORK {
                        self.hit(j, s.dmg, s.k, true)
                    }
                    if s.pierce == 0 {
                        s.ttl = 0.;
                        break;
                    }
                    s.pierce -= 1;
                }
            }
            if s.ttl <= 0. {
                if s.k == arm_id::FIREWORK {
                    self.nova(s.p, 48., s.dmg, OR);
                    self.effect(5, s.p, Vec2::ZERO, OR, 48., 0., 0.38, 0);
                    self.burst(s.p, OR, 12);
                    self.shake = 2.5;
                    self.sfx.play(Cue::Blast)
                }
                if s.k == arm_id::RIPTIDE && !s.back {
                    s.back = true;
                    s.ttl = 1.6;
                    s.last = 0
                } else {
                    continue;
                }
            }
            if !s.back
                && (s.p.x < 0. || s.p.y < 0. || s.p.x > 640. || s.p.y > 360.)
                && s.k != arm_id::RIPTIDE
            {
                continue;
            }
            self.shots.push(s);
            // Keep processed shots in the prefix.
            let last = self.shots.len() - 1;
            self.shots.swap(i, last);
            i += 1;
        }
    }
    pub(super) fn collect(&mut self, dt: f32) {
        let mut i = 0;
        while i < self.enemies.len() {
            if self.enemies[i].hp > 0. {
                i += 1;
                continue;
            }
            let e = self.enemies.swap_remove(i);
            self.kills += 1;
            if self.cores[2] && self.kills % 12 == 0 {
                self.hp = (self.hp + 4.).min(self.max)
            }
            self.charge = (self.charge
                + self.gain
                    * if self.bloom > 0. {
                        0.
                    } else if e.elite {
                        6.
                    } else {
                        1.55
                    })
            .min(100.);
            if self.p.distance(e.p) < 86. {
                self.close += 1;
                if self.cyber[Cyber::BloodLoop as usize] && self.close % 8 == 0 {
                    self.hp = (self.hp + 5.).min(self.max)
                }
                if self.hero == 1 {
                    self.cool -= 0.105
                }
            }
            if self.cyber[Cyber::AcidRain as usize] && e.toxic > 0. {
                for b in &mut self.enemies {
                    if b.p.distance(e.p) < 71. {
                        b.dot = b.dot.max(e.dot);
                        b.toxic = 2.;
                        b.chill = 2.
                    }
                }
                self.effect(1, e.p, Vec2::ZERO, GREEN, 71., 0., 0.27, 0)
            }
            if self.cyber[Cyber::Aftershock as usize] && self.kills % 10 == 0 {
                self.nova(e.p, 67., 60., OR)
            }
            self.burst(e.p, COLORS[e.k], if e.k >= FIRST_BOSS { 55 } else { 9 });
            self.effect(1, e.p, Vec2::ZERO, COLORS[e.k], e.r * 1.6, 0., 0.18, 0);
            self.sfx.play(Cue::Kill);
            if e.k >= FIRST_BOSS {
                self.shots.retain(|s| s.k != HOSTILE_SHOT);
                self.zones.clear();
                self.shake = 6.;
                self.freeze = 0.12;
                self.money += 25;
                self.sfx.play(Cue::Bloom)
            }
            for _ in 0..if e.elite { 3 } else { 1 } {
                self.drops.push(Drop {
                    p: e.p,
                    med: false,
                    age: 0.,
                })
            }
            if self.rng.roll(if self.cyber[Cyber::Scrapper as usize] {
                43
            } else {
                145
            }) == 0
            {
                self.drops.push(Drop {
                    p: e.p,
                    med: true,
                    age: 0.,
                })
            }
        }
        self.drops.retain_mut(|x| {
            x.age += dt;
            let d = self.p - x.p;
            if d.length() < 12. {
                if x.med {
                    self.hp = (self.hp + 7.).min(self.max)
                } else {
                    self.xp += 1;
                    if self.xp % (4 + self.mode.min(1) as i32) == 0 {
                        self.money += 1
                    }
                }
                self.sfx.play(Cue::Pickup);
                false
            } else {
                if d.length() < self.magnet || self.bloom > 0. {
                    x.p += d.normalize_or_zero() * dt * 278.
                }
                true
            }
        })
    }
}
