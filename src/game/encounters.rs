//! Enemy spawning, movement, attacks and environmental hazards.
use super::*;

impl Run {
    pub fn spawn_enemy(&mut self, k: usize, p: Vec2, elite: bool) {
        let stats = &ENEMIES[k - FIRST_ENEMY];
        let w = self.wave as f32;
        let max = stats.hp
            * (if k >= FIRST_BOSS {
                1.
            } else {
                (0.85 + w * w * 0.052 + w * w * w * 0.0052) * if elite { 2.3 } else { 1. }
            })
            * (1. + 0.34 * self.mode as f32);
        self.seq += 1;
        self.enemies.push(Enemy {
            p,
            k,
            hp: max,
            max,
            r: stats.radius * if elite { 1.25 } else { 1. },
            age: -0.62,
            hit: 0.,
            toxic: 0.,
            dot: 0.,
            chill: 0.,
            cd: 1. + self.rng.unit(),
            aim: Vec2::ZERO,
            step: 0,
            recoil: 0.,
            contact: 0.,
            elite,
            push: Vec2::ZERO,
            id: self.seq,
        });
    }
    pub(super) fn spawns(&mut self, dt: f32) {
        let w = self.wave;
        let n = w as f32;
        self.spawn -= dt;
        if self.spawn <= 0. && self.enemies.len() < SPAWN_LIMIT {
            let pack = self.encounter().pack + usize::from(self.rng.roll(3) == 0);
            let overtime = self.timer > self.duration();
            self.spawn = if overtime {
                2.4
            } else {
                (0.87 - n * 0.033)
                    * (if self.boss() { 1.44 } else { 1. })
                    * (1. - 0.10 * self.mode as f32)
                    * (if self.timer > self.duration() * 0.65 {
                        0.79
                    } else {
                        1.
                    })
            };
            for _ in 0..pack {
                let a = self.rng.unit();
                let mut p = match self.rng.roll(4) {
                    0 => vec2(40., 52. + a * 258.),
                    1 => vec2(600., 52. + a * 258.),
                    2 => vec2(40. + a * 560., 52.),
                    _ => vec2(40. + a * 560., 310.),
                };
                if p.distance(self.p) < 115. {
                    p = MID * 2. - p
                }
                let b = self.rng.roll(100);
                let k = if w == 1 && b < 24 {
                    7
                } else if w >= 7 && b < 5 {
                    12
                } else if w >= 5 && b < 14 {
                    11
                } else if w >= 3 && b < 26 {
                    9
                } else if w >= 5 && b < 37 {
                    10
                } else if w >= 2 && b < if w == 2 { 14 } else { 51 } {
                    8
                } else if w >= 2 && b < if w == 2 { 72 } else { 70 } {
                    7
                } else {
                    6
                };
                let elite = self.active(4) && self.rng.roll(4) == 0
                    || w >= 6 && self.rng.roll(13 - self.mode * 2) == 0;
                self.spawn_enemy(k, p, elite)
            }
        }
        self.hazard -= dt;
        if self.hazard <= 0. {
            let pattern = if self.active(1) {
                Pattern::Rails(3)
            } else {
                self.encounter().hazards
            };
            let (kind, count) = match pattern {
                Pattern::Off => return,
                Pattern::Rails(n) => (Hazard::Rail, n),
                Pattern::Strikes => (Hazard::Strike, 3),
            };
            self.hazard = self.encounter().hazard_period;
            for i in 0..count {
                let p = if i == 0 {
                    self.p
                } else {
                    vec2(50. + self.rng.unit() * 540., 60. + self.rng.unit() * 240.)
                };
                self.zones.push(Zone::new(p, kind))
            }
        }
    }
    pub(super) fn ai(&mut self, dt: f32) {
        let t = if self.bloom > 0. { dt * 0.64 } else { dt };
        let fast = self.active(0);
        let mut damage = 0.0f32;
        let w = self.wave as f32;
        for i in 0..self.enemies.len() {
            let (left, right) = self.enemies.split_at_mut(i);
            let (e, tail) = right.split_first_mut().unwrap();
            e.age += t;
            if e.age < 0. {
                continue;
            }
            e.hit -= dt;
            e.recoil = (e.recoil - t).max(0.);
            e.contact = (e.contact - t).max(0.);
            e.chill -= dt;
            e.toxic -= dt;
            if e.toxic > 0. {
                self.damage_fraction += (dt * e.dot).min(e.hp);
                self.damage += self.damage_fraction.trunc() as i32;
                self.damage_fraction = self.damage_fraction.fract();
                e.hp -= dt * e.dot
            } else {
                e.dot = 0.
            }
            if e.hp <= 0. {
                continue;
            }
            let k = e.k;
            let boss = k >= FIRST_BOSS;
            let v = self.p - e.p;
            let dist = v.length();
            let f = v.normalize_or_zero();
            let mut speed = ENEMIES[k - FIRST_ENEMY].speed
                * (1.04 + 0.071 * w)
                * (1. + self.mode as f32 * 0.11);
            if fast {
                speed *= 1.3
            }
            if e.elite {
                speed *= 1.16
            }
            if e.chill > 0. {
                speed *= if self.cores[3] && self.bloom > 0. {
                    0.0
                } else {
                    0.52
                }
            }
            let mut vel = f * speed;
            if k == 7 {
                vel += f.perp() * (e.age * 5.).sin() * 30.
            }
            if k == 9 || k == 12 || k == 14 {
                vel = f * ((dist - 145.) * 2.).clamp(-speed, speed) + f.perp() * speed * 0.52
            }
            e.cd -= t;
            let rage = e.hp < e.max * 0.48;
            if k == 11 || k == 13 || k == 15 && e.step % 2 == 0 {
                if e.cd <= RUSH_LOCK && e.cd > 0. {
                    if e.aim == Vec2::ZERO {
                        e.aim = f
                    }
                    vel = Vec2::ZERO
                }
                if e.cd <= 0. {
                    vel = e.aim * e.rush_speed();
                    if e.cd < -RUSH_TIME {
                        e.cd = if boss && rage { 1.1 } else { 2.25 };
                        e.step += 1;
                        e.aim = Vec2::ZERO;
                        if boss {
                            self.zones.push(Zone::new(e.p, Hazard::Slam))
                        }
                    }
                }
            }
            if k == 9 || boss {
                let shoot = if k == 9 {
                    e.cd <= 0.
                } else {
                    (e.age / e.volley_period()).floor() > ((e.age - t) / e.volley_period()).floor()
                };
                if k == 9 && e.cd < SIGHT_LOCK {
                    if e.aim == Vec2::ZERO {
                        e.aim = f
                    }
                    vel = Vec2::ZERO
                }
                if shoot {
                    e.recoil = 0.21;
                    let n = e.barrels();
                    for b in 0..n {
                        let a = if boss {
                            f.to_angle() + TAU * b as f32 / n as f32 + e.age * 0.75
                        } else {
                            e.aim.to_angle() + e.spread(b)
                        };
                        self.shots.push(Shot {
                            source: k,
                            p: e.p,
                            v: dir(a)
                                * if boss {
                                    if k == 14 && b % 2 == 0 {
                                        140.
                                    } else {
                                        93.
                                    }
                                } else {
                                    137.
                                },
                            dmg: 7. + w * 0.66,
                            k: HOSTILE_SHOT,
                            pierce: 0,
                            ttl: 5.,
                            last: 0,
                            back: false,
                            age: 0.,
                        });
                    }
                    if k == 9 {
                        e.cd = 2.45;
                        e.aim = Vec2::ZERO
                    }
                    if k == 15 {
                        e.step += 2;
                        if e.step % 2 == 1 {
                            e.step += 1;
                            e.cd = 1.2
                        }
                    }
                    if k >= 14 {
                        self.zones.push(Zone::new(self.p, Hazard::Mark))
                    }
                }
            }
            if k == 10 && dist < 32. {
                e.cd = e.cd.min(0.46);
                vel = Vec2::ZERO
            }
            if k == 10 && e.cd <= 0. && dist < 40. {
                self.zones.push(Zone::new(e.p, Hazard::Mine));
                e.hp = 0.;
                continue;
            }
            if k == 12 && e.cd <= 0. {
                e.recoil = 0.24;
                e.cd = 2.2;
                self.fx.push(Effect {
                    p: e.p,
                    k: 8,
                    c: GREEN,
                    t: 0.4,
                    ttl: 0.4,
                    v: Vec2::ZERO,
                    a: 0.,
                    r: 91.,
                    n: 0,
                });
                for b in left.iter_mut().chain(tail.iter_mut()) {
                    if b.hp > 0. && b.k < FIRST_BOSS && b.p.distance(e.p) < 91. {
                        b.hp = (b.hp + 22.).min(b.max)
                    }
                }
            }
            for b in left.iter_mut() {
                if b.age < 0. {
                    continue;
                }
                let delta = e.p - b.p;
                let r = (b.r + e.r) * 0.87;
                if delta.length_squared() < r * r {
                    let q = delta.normalize_or_zero() * (r - delta.length()) * 0.28;
                    if !boss {
                        e.p += q
                    }
                    if b.k < FIRST_BOSS {
                        b.p = clamp(b.p - q)
                    }
                }
            }
            e.p = clamp(e.p + vel * t + e.push * dt);
            e.push *= (-11. * dt).exp();
            if e.p.distance(self.p) < e.r + 5. {
                damage = damage.max((8. + w * 0.83) * if boss || k == 8 { 1.45 } else { 1. });
                if e.contact <= 0. {
                    e.contact = 0.22;
                }
                e.push = -f * 140.
            }
        }
        for z in &mut self.zones {
            z.t -= t;
            if z.t <= 0.
                && z.t > -t
                && (if z.kind == Hazard::Rail {
                    (z.p.x - self.p.x).abs()
                } else {
                    z.p.distance(self.p)
                }) < z.r + 3.
            {
                damage = damage.max(11. + w)
            }
        }
        self.zones.retain(|z| z.t > -0.19);
        if damage > 0. {
            self.hurt(damage)
        }
    }
}
