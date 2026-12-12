use crate::{data::*, game::*};
use macroquad::prelude::{vec2, Vec2};
// The tour uses real attack and projectile updates with reproducible target positions.
pub fn showcase(k: usize) -> Run {
    let mut s = Run::new(0, 0, 0, 42, false);
    s.rigs.clear();
    s.equip(k);
    for _ in 0..READY_FRAMES {
        s.tick(Input::default())
    }
    s.fx.clear();
    let r = if melee(k) {
        s.reach(k) * 0.87
    } else {
        s.reach(k).min(152.) * 0.88
    };
    for (i, e) in s.enemies.iter_mut().enumerate() {
        let angle = [-0.26, 0.28, -0.86, 1.24, -2.08][i];
        e.p = MID + dir(angle) * (r + i as f32 * 3.);
        e.age = 1.;
        e.hp = 999.;
        e.max = 999.;
    }
    const SHOWCASE_TICKS: [usize; WEAPON_COUNT] = [11, 10, 3, 10, 19, 6, 6, 4, 7, 5, 8, 16, 6, 12];
    for _ in 0..SHOWCASE_TICKS[k] {
        s.tick(Input::default())
    }
    s
}
// Exercise the same warnings, release frames and projectile motion used in a run.
fn threat_scene(frame: usize) -> (Run, usize) {
    let mut s = Run::new(0, 0, 0, 32, false);
    for _ in 0..READY_FRAMES {
        s.tick(Input::default())
    }
    s.enemies.clear();
    s.fx.clear();
    s.wave = 6;
    s.timer = 10.;
    s.spawn = 60.;
    s.hazard = 60.;
    s.held = 2.;
    s.inv = 3.;
    s.rigs.iter_mut().for_each(|b| b.cd = 6.);
    let spawn = |s: &mut Run, k, p, cd, age, elite| {
        s.spawn_enemy(k, p, elite);
        let e = s.enemies.last_mut().unwrap();
        e.age = age;
        e.cd = cd;
    };
    let frames = match frame {
        34 | 35 => {
            s.wave = 3;
            s.zones.push(Zone::new(vec2(265., 170.), Hazard::Rail));
            spawn(&mut s, 9, vec2(483., 117.), 1.55, 1., false);
            spawn(&mut s, 8, vec2(185., 231.), 1., 1., false);
            if frame == 34 {
                57
            } else {
                82
            }
        }
        36 | 37 => {
            spawn(&mut s, 11, vec2(192., 124.), 0.63, 1., false);
            spawn(&mut s, 11, vec2(421., 249.), 0.58, 1., true);
            spawn(&mut s, 9, vec2(478., 131.), 0.67, 1., false);
            if frame == 36 {
                24
            } else {
                50
            }
        }
        38 => {
            spawn(&mut s, 9, vec2(143., 211.), 0.4, 1., true);
            spawn(&mut s, 9, vec2(487., 119.), 0.96, 1., false);
            spawn(&mut s, 12, vec2(428., 261.), 0.85, 1., false);
            55
        }
        39..=41 => {
            s.wave = (frame - 38) * 4;
            spawn(&mut s, frame - 26, vec2(221., 155.), 2.1, 1.79, false);
            if frame == 39 {
                57
            } else {
                49
            }
        }
        42 | 43 => {
            s.zones.push(Zone::new(vec2(415., 203.), Hazard::Mark));
            s.zones.push(Zone::new(vec2(192., 175.), Hazard::Slam));
            spawn(&mut s, 10, vec2(317., 153.), 0.2, 1., false);
            if frame == 42 {
                28
            } else {
                53
            }
        }
        45..=47 => {
            s.wave = 12;
            spawn(&mut s, 15, vec2(210., 150.), 0.7, 1.5, false);
            [22, 35, 45][frame - 45]
        }
        _ => {
            for (i, k) in [6, 7, 8].into_iter().enumerate() {
                spawn(
                    &mut s,
                    k,
                    MID + dir(i as f32 * std::f32::consts::TAU / 3.) * 17.,
                    0.3,
                    1.,
                    false,
                )
            }
            5
        }
    };
    (s, frames)
}

pub fn threat_showcase(frame: usize) -> Run {
    let (mut s, frames) = threat_scene(frame);
    for _ in 0..frames {
        s.tick(Input::default())
    }
    s
}

// Two simulation ticks per capture for a 30 fps motion review.
pub fn review_frame(s: &mut Run, frame: usize) -> bool {
    let Some(&scene) = [34, 36, 38, 40, 45].get(frame / 54) else {
        return false;
    };
    let i = frame % 54;
    if i == 0 {
        *s = threat_scene(scene).0;
        s.inv = 0.;
        if scene == 34 {
            s.zones[0].p = s.p
        }
    }
    let walk = match (scene, i) {
        (34, 18..=35) => Vec2::X,
        (36, 13..=26) | (38, 13..=25) => Vec2::NEG_Y,
        (40, 13..=34) => Vec2::X,
        (45, 16..=34) => Vec2::Y,
        _ => Vec2::ZERO,
    };
    for _ in 0..2 {
        s.tick(Input {
            walk,
            ..Default::default()
        });
    }
    true
}
pub fn drive(s: &mut Run, style: usize) {
    match s.phase {
        Phase::Clear if s.transition >= RECAP_SETTLED => s.confirm_clear(),
        Phase::Ready | Phase::Clear | Phase::Down => s.tick(Input::default()),
        Phase::Fight => {
            let t = s.timer * 0.72;
            let mut dest = MID + vec2(t.cos() * 184., t.sin() * 94.);
            if s.held < 1. && s.timer > 4. && s.timer < 11. {
                dest = s.tap
            }
            let mut walk = (dest - s.p).normalize_or_zero();
            let mut danger = false;
            for e in &s.enemies {
                let v = s.p - e.p;
                if e.age >= 0. && v.length() < e.r + 29. {
                    walk += v.normalize_or_zero() * 0.82;
                    if v.length() < e.r + 14. {
                        danger = true
                    }
                }
                if e.k >= FIRST_BOSS && style == 1 && v.length() > 60. {
                    walk = -v.normalize_or_zero()
                }
            }
            for z in &s.zones {
                let v = s.p - z.p;
                if z.t < 0.4
                    && z.t > 0.
                    && if z.kind == Hazard::Rail {
                        v.x.abs() < z.r + 9.
                    } else {
                        v.length() < z.r + 9.
                    }
                {
                    walk = vec2(if v.x < 0. { -1. } else { 1. }, 0.);
                    danger = true
                }
            }
            for b in &s.shots {
                if b.k == HOSTILE_SHOT && s.p.distance(b.p) < 17. {
                    danger = true
                }
            }
            if dest.distance(s.p) < 4. && !danger {
                walk = Vec2::ZERO
            }
            s.tick(Input {
                walk,
                dash: danger && s.inv <= 0.,
                bloom: true,
                aim: None,
            })
        }
        Phase::Level => {
            let j = (0..3)
                .max_by_key(|&i| {
                    let k = s.choices[i] - WEAPON_COUNT;
                    match k {
                        6 if style == 1 => 11,
                        7 if style == 2 => 11,
                        0 | 1 | 2 | 3 | 10 => 10,
                        4 | 8 | 15 | 17 => 8,
                        k if k >= MODS.len() => 9,
                        _ => 0,
                    }
                })
                .unwrap();
            s.choose(j)
        }
        Phase::Core => s.core(if s.encounter().core_start == Some(0) {
            [1, 0, 1][style]
        } else {
            [1, 2, 0][style]
        }),
        Phase::Market => {
            for _ in 0..6 {
                for j in [0, 1, 3, 2] {
                    let k = s.cards[j].id;
                    if k == EMPTY.id {
                        continue;
                    }
                    if k < WEAPON_COUNT && ((style == 1 && !melee(k)) || (style == 2 && melee(k))) {
                        continue;
                    }
                    s.buy(j);
                }
                if s.money < s.price() + 30 {
                    break;
                }
                s.roll(false)
            }
            s.next()
        }
        _ => {}
    }
}
#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn economy() {
        let mut s = Run::new(1, 0, 0, 11, false);
        s.money = 100;
        s.roll(true);
        s.cards[0].lock = true;
        let id = s.cards[0].id;
        s.roll(false);
        assert_eq!(s.cards[0].id, id);
        assert_eq!(s.money, 94);
        assert!(s.buy(0));
        assert!(!s.buy(0));
        assert!(s.equip(0));
        assert!(s.equip(0));
        assert!(s.equip(0));
        if s.rigs.iter().find(|a| a.k == 0).unwrap().tier < 4 {
            s.equip(0);
        }
        assert!(!s.equip(0));
    }
    #[test]
    fn benchmark() {
        for (mode, mode_name) in MODES.iter().enumerate() {
            for h in 0..6 {
                let mut wins = 0;
                let mut waves = 0;
                let mut kills = 0;
                let mut hp = 0.;
                let mut levels = 0;
                let mut balance = 0;
                let n = 16;
                for seed in 1..=n {
                    let mut s = Run::new(h, mode, 0, seed, false);
                    for _ in 0..54000 {
                        drive(&mut s, [0, 1, 2, 1, 2, 0][h]);
                        if matches!(s.phase, Phase::Won | Phase::Lost) {
                            break;
                        }
                    }
                    assert!(matches!(s.phase, Phase::Won | Phase::Lost));
                    if s.phase == Phase::Won {
                        wins += 1
                    }
                    waves += s.wave;
                    kills += s.kills;
                    hp += s.hp.max(0.) / s.max;
                    levels += s.level;
                    balance += s.money;
                }
                println!(
                    "{} {:6} wins {}/{} wave {:.1} kills {} level {} cash {} hp {:.0}%",
                    mode_name,
                    NAMES[h],
                    wins,
                    n,
                    waves as f32 / n as f32,
                    kills / n as i32,
                    levels / n as i32,
                    balance / n as i32,
                    hp * 100. / n as f32
                )
            }
        }
    }
}

#[cfg(test)]
mod checks {
    use super::*;
    #[test]
    fn profile_round_trip() {
        use crate::profile::Save;
        let mut s = Save::load();
        s.open = 4095;
        s.bank = 23;
        s.chip = 5;
        s.quiet = true;
        s.show_fps = true;
        s.music = 0;
        s.record[3] = 13;
        assert!(s.write());
        s.bank -= 5;
        assert!(s.write());
        let r = Save::load();
        assert_eq!(r.bank, 18);
        assert!(r.has(11));
        assert_eq!(r.chip, 5);
        assert!(r.quiet);
        assert!(r.show_fps);
        assert_eq!(r.music, 0);
        assert_eq!(r.record[3], 13);
    }
    fn advance(s: &mut Run, frames: u16) {
        for _ in 0..frames {
            s.tick(Input::default())
        }
    }
    #[test]
    fn countdown_keeps_all_combat_time_and_allows_positioning() {
        let mut s = Run::new(0, 0, 0, 42, false);
        let total: f32 = (1..=12)
            .map(|w| {
                s.wave = w;
                s.duration()
            })
            .sum();
        assert_eq!(total, 540.);
        s.wave = 1;
        s.charge = 100.;
        for frame in 0..READY_FRAMES {
            assert_eq!(s.phase, Phase::Ready);
            assert_eq!(s.transition, frame);
            assert!(s.enemies.is_empty() && s.shots.is_empty());
            s.tick(Input {
                walk: Vec2::X,
                dash: true,
                bloom: true,
                aim: Some(MID),
            });
        }
        assert!(s.p.x > MID.x);
        assert_eq!((s.timer, s.cool, s.charge), (0., 0., 100.));
        assert_eq!(s.phase, Phase::Fight);
        advance(&mut s, 1);
        assert!(s.timer > 0. && s.timer < 0.02);
    }
    #[test]
    fn timeout_recap_stops_damage_and_preserves_last_draft() {
        let mut s = Run::new(0, 0, 0, 42, false);
        advance(&mut s, READY_FRAMES);
        s.timer = s.duration();
        s.xp = s.need();
        s.tick(Input::default());
        assert_eq!(s.phase, Phase::Clear);
        let settled = (s.hp, s.money, s.kills);
        advance(&mut s, RECAP_READY - 1);
        s.confirm_clear();
        assert_eq!(s.phase, Phase::Clear);
        advance(&mut s, u16::MAX);
        assert_eq!(s.phase, Phase::Clear);
        assert_eq!(settled, (s.hp, s.money, s.kills));
        assert!(s.enemies.is_empty() && s.shots.is_empty());
        s.confirm_clear();
        s.confirm_clear();
        assert_eq!(s.phase, Phase::Level);
        s.choose(0);
        assert_eq!(s.phase, Phase::Market);
    }
    #[test]
    fn market_requires_confirmation_and_cannot_reroll_by_confirming_twice() {
        let mut s = Run::new(0, 0, 0, 123, false);
        advance(&mut s, READY_FRAMES);
        s.timer = s.duration();
        advance(&mut s, 600);
        assert!(s.recap_ready());
        s.confirm_clear();
        assert_eq!(s.phase, Phase::Market);
        let seed = s.rng.0;
        s.confirm_clear();
        assert_eq!(seed, s.rng.0);
    }
    #[test]
    fn victory_and_defeat_wait_for_their_outros() {
        let mut s = Run::new(0, 0, 0, 99, false);
        s.wave = 11;
        s.next();
        advance(&mut s, READY_FRAMES);
        s.timer = s.duration();
        s.enemies.clear();
        advance(&mut s, 1);
        assert_eq!(s.phase, Phase::Clear);
        advance(&mut s, RECAP_READY);
        s.confirm_clear();
        assert_eq!(s.phase, Phase::Won);

        let mut s = Run::new(0, 0, 0, 99, false);
        advance(&mut s, READY_FRAMES);
        s.inv = 0.;
        s.shots.push(Shot {
            source: 9,
            p: s.p,
            v: Vec2::ZERO,
            k: HOSTILE_SHOT,
            dmg: 999.,
            ttl: 1.,
            pierce: 0,
            last: 0,
            back: false,
            age: 0.,
        });
        advance(&mut s, 1);
        assert_eq!(s.phase, Phase::Down);
        advance(&mut s, DOWN_FRAMES);
        assert_eq!(s.phase, Phase::Lost);
    }
    #[test]
    fn boss_is_required_and_cores_are_exclusive() {
        let mut s = Run::new(0, 0, 0, 340, false);
        s.wave = 3;
        s.enemies.clear();
        s.next();
        advance(&mut s, READY_FRAMES);
        s.timer = s.duration();
        s.tick(Input::default());
        assert_eq!(s.phase, Phase::Fight);
        s.enemies.clear();
        s.tick(Input::default());
        assert_eq!(s.phase, Phase::Clear);
        advance(&mut s, RECAP_READY);
        s.confirm_clear();
        assert_eq!(s.phase, Phase::Core);
        s.core(0);
        s.core(1); // A second acceptance cannot install another core.
        assert_eq!(s.phase, Phase::Market);
        assert!(s.cores[0]);
        assert_eq!(s.cores.iter().filter(|&&v| v).count(), 1);
        s.next();
        assert_eq!(s.wave, 5);
        assert_eq!(s.phase, Phase::Ready)
    }
    #[test]
    fn bounty_ends_and_pays_once() {
        for seed in 1..18 {
            let mut s = Run::new(0, 0, 0, seed, false);
            let job = s.contract(2);
            s.risk = true;
            s.next();
            advance(&mut s, READY_FRAMES);
            assert!(s.active(job));
            s.timer = s.duration();
            let bank = s.money;
            s.tick(Input::default());
            advance(&mut s, RECAP_READY);
            s.confirm_clear();
            assert_eq!(s.money, bank + 35);
            assert!(!s.risk);
            assert_eq!(s.jobs, 1);
            s.next();
            assert!(!s.active(job));
        }
    }
    #[test]
    fn enemy_volleys_and_locked_dashes() {
        for (frame, k, count) in [(38, 9, 3), (39, 13, 10), (40, 14, 15), (41, 15, 18)] {
            let s = threat_showcase(frame);
            assert_eq!(s.shots.len(), count);
            assert!(s
                .shots
                .iter()
                .all(|b| b.k == HOSTILE_SHOT && b.source == k && b.age > 0.));
        }
        let lock = threat_showcase(36);
        let rush = threat_showcase(37);
        for (before, during) in lock.enemies.iter().zip(&rush.enemies).take(2) {
            assert!(before.cd > 0. && during.cd < 0.);
            assert_ne!(before.aim, Vec2::ZERO);
            assert_eq!(before.aim, during.aim);
            let distance = (during.p - before.p).length();
            assert!(distance > 0. && distance <= RUSH_TIME * during.rush_speed());
        }
    }
    #[test]
    fn hazards_damage_only_on_discharge() {
        for (kind, frames, radius) in [
            (Hazard::Rail, 78, 16.),
            (Hazard::Strike, 78, 34.),
            (Hazard::Slam, 49, 58.),
            (Hazard::Mine, 44, 42.),
            (Hazard::Mark, 69, 41.),
        ] {
            let mut s = Run::new(0, 0, 0, 175, false);
            advance(&mut s, READY_FRAMES);
            s.enemies.clear();
            s.spawn = 10.;
            s.inv = 0.;
            let p = if kind == Hazard::Rail {
                MID + Vec2::Y * 80.
            } else {
                MID
            };
            let z = Zone::new(p, kind);
            assert_eq!(z.r, radius);
            s.zones.push(z);
            let hp = s.hp;
            advance(&mut s, frames - 1);
            assert_eq!(hp, s.hp);
            advance(&mut s, 2);
            assert!(s.hp < hp && s.zones[0].t <= 0.);
            let after = s.hp;
            s.inv = 0.;
            // Getting hit briefly freezes all combat, including the fading discharge.
            let frozen = s.zones[0].t;
            let hit_stop = (s.freeze * 60.).ceil() as u16;
            advance(&mut s, hit_stop);
            assert_eq!(s.zones[0].t, frozen);
            advance(&mut s, 13);
            assert!(s.zones.is_empty());
            assert_eq!(after, s.hp)
        }
    }
    #[test]
    fn all_weapons_damage_and_survive_boundaries() {
        for (k, arm) in ARMS.iter().enumerate() {
            let mut s = Run::new(0, 0, 0, 12, false);
            s.rigs.clear();
            s.equip(k);
            advance(&mut s, READY_FRAMES);
            s.enemies.truncate(1);
            s.enemies[0].p = s.p + Vec2::X * 31.;
            s.enemies[0].age = 1.;
            for _ in 0..60 {
                s.tick(Input::default())
            }
            assert_eq!(
                s.sfx.attacks,
                std::array::from_fn(|i| i == k),
                "{}",
                arm.name
            );
            assert!(s.damage > 0, "{}", arm.name);
            assert!(s.kills > 0, "{}", arm.name)
        }
    }
    #[test]
    fn replay_is_deterministic() {
        let replay = || {
            let mut s = Run::new(2, 1, 0, 4639, true);
            for _ in 0..54000 {
                if matches!(s.phase, Phase::Won | Phase::Lost) {
                    break;
                }
                drive(&mut s, 2)
            }
            assert!(matches!(s.phase, Phase::Won | Phase::Lost));
            (s.score(), s.kills, s.damage, s.hp, s.rng.0)
        };
        assert_eq!(replay(), replay())
    }
    #[test]
    fn dash_shields_and_bloom_clears() {
        let mut s = Run::new(5, 0, 0, 725, false);
        advance(&mut s, READY_FRAMES);
        s.inv = 0.;
        s.charge = 100.;
        s.hp = 50.;
        s.shots.push(Shot {
            source: 9,
            p: MID,
            v: Vec2::X,
            k: HOSTILE_SHOT,
            dmg: 100.,
            ttl: 1.,
            pierce: 0,
            last: 0,
            back: false,
            age: 0.,
        });
        s.tick(Input {
            dash: true,
            bloom: true,
            walk: Vec2::X,
            aim: None,
        });
        assert!(s.inv > 0. && s.bloom > 0. && s.p.x > MID.x && s.hp > 50.);
        assert!(s.shots.iter().all(|b| b.k != HOSTILE_SHOT));
    }
}

#[test]
fn build_tags_respond_to_sales() {
    let mut s = Run::new(2, 0, 0, 90, false);
    s.equip(1);
    s.equip(13);
    assert!(s.focus());
    s.equip(10);
    assert!(s.mixed());
    assert!(!s.focus());
    s.sell(3);
    assert!(s.focus());
    assert!(!s.mixed());
}

#[test]
fn pause_preserves_countdown_frame() {
    use crate::ui::{App, Screen};
    let mut game = App::new(true);
    game.go(Screen::Run);
    let advance = |game: &mut App, n: usize| {
        for _ in 0..n {
            if game.simulation_active() {
                game.s.tick(Input::default())
            }
        }
    };
    advance(&mut game, 75);
    game.go(Screen::Pause);
    advance(&mut game, 240);
    assert_eq!((game.s.phase, game.s.transition), (Phase::Ready, 75));
    game.go(Screen::Run);
    advance(&mut game, 105);
    assert_eq!((game.s.phase, game.s.timer), (Phase::Fight, 0.));
}
