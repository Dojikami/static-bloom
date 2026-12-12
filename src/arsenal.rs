//! Local-space silhouettes for the shop, rig and projectiles.
use crate::art::batch::draw_triangle;
use crate::{
    art::{arc, col, disk, fill, line, Art},
    data::*,
    game::*,
};
use macroquad::prelude::{vec2, Vec2};
use std::f32::consts::{PI, TAU};

pub(crate) fn spike(p: Vec2, v: Vec2, width: f32, c: u32, alpha: f32) {
    let n = v.normalize_or_zero().perp() * width * 0.5;
    draw_triangle(p - n, p + n, p + v, col(c, alpha));
}
pub(crate) fn gem(p: Vec2, v: Vec2, width: f32, c: u32, alpha: f32) {
    spike(p, v, width, c, alpha);
    spike(p, -v, width, c, alpha)
}

pub fn weapon(k: usize, p: Vec2, a: f32, s: f32) {
    let d = dir(a) * s;
    let n = d.perp() * if d.x < 0. { -1. } else { 1. };
    let c = ARMS[k].c;
    let pt = |x: f32, y: f32| p + d * x + n * y;
    let strip = |x, y, u, v, w: f32, h| line(pt(x, y), pt(u, v), w * s, h, 1.);
    let stud = |x, y, r: f32, h| disk(pt(x, y), r * s, h, 1.);
    let steel = 0x536586;
    let shadow = 0x23334f;
    if k == arm_id::HALO || k == arm_id::RIPTIDE {
        let blades = if k == arm_id::HALO { 6 } else { 3 };
        let r = if k == arm_id::HALO { 7. } else { 5. };
        disk(p, r * s, INK, 1.);
        arc(p, r * s, a, TAU, s * 2.2, steel, 1.);
        for j in 0..blades {
            let u = a + TAU * j as f32 / blades as f32;
            let b = dir(u) * s;
            let q = p + b * r;
            if k == arm_id::HALO {
                arc(p, r * s, u, 0.79, s * 2.3, c, 1.);
                gem(q, b * 3., 2.5 * s, ICE, 1.);
            } else {
                let tip = p + b * 9. - b.perp() * 5.;
                draw_triangle(q + b.perp() * 4., p + b * 2., tip, col(c, 1.));
                line(q + b.perp() * 4., tip, s * 1.6, ICE, 1.);
            }
        }
        gem(p, d * 4., 8. * s, c, 1.);
        stud(0., 0., 1.7, ICE);
    } else if melee(k) {
        strip(-11., 0., 6., 0., 5., INK);
        strip(-10., 0., 6., 0., 2.2, steel);
        for i in [-9., -6.] {
            strip(i, -1., i - 1., 1., 1., c)
        }
        match k {
            arm_id::MOON_EDGE => {
                strip(-3., -4., -3., 4., 2., GOLD);
                strip(-2., 0., 10., -1., 4., INK);
                strip(-2., 0., 10., -1., 3., c);
                strip(-2., -1., 10., -2., 1., ICE);
                draw_triangle(pt(9., -2.5), pt(9., 0.5), pt(15., -5.), col(ICE, 1.));
                strip(0., 0., 5., -0.4, 1., steel)
            }
            arm_id::RED_THREAD => {
                for h in [-1., 1.] {
                    strip(-4., 0., 0., 3. * h, 3., steel);
                    strip(0., 3. * h, 7., 2. * h, 3., c);
                    strip(1., 3.8 * h, 7., 3. * h, 1., ICE);
                    spike(pt(7., 2. * h), d * 4. - n * h * 2., 3. * s, c, 1.);
                }
                stud(-3., 0., 2., GOLD)
            }
            arm_id::FAULT_LINE => {
                strip(6., -9., 6., 9., 11., INK);
                strip(6., -8., 6., 8., 9., steel);
                strip(6., -5., 6., 5., 7., shadow);
                for h in [-1., 1.] {
                    strip(1., 7. * h, 11., 7. * h, 3., c);
                    strip(3., 6. * h, 8., 6. * h, 1., ICE);
                    strip(9., 6. * h, 9., 3. * h, 2., GOLD);
                }
                gem(pt(6., 0.), 4. * d, 8. * s, c, 1.);
                stud(6., 0., 1.7, ICE)
            }
            arm_id::LANCER => {
                strip(-3., 0., 8., 0., 3., DIM);
                for h in [-1., 1.] {
                    strip(0., 4. * h, 5., 1. * h, 2., CY);
                    strip(3., 0., 8., 2. * h, 2., steel)
                }
                spike(pt(7., 0.), d * 10., 6. * s, ICE, 1.);
                spike(pt(6., 0.), d * 8., 2. * s, 0x3ebdff, 1.)
            }
            _ => {
                for j in 0..3 {
                    let h = j as f32 - 1.;
                    strip(-4., 0., 0., h * 3., 3., shadow);
                    strip(0., h * 3., 6. - h, h * 3., 2., c);
                    spike(pt(6. - h, 3. * h), d * (5. - h) - n * 3., 2.4 * s, ICE, 1.);
                }
                stud(-4., 0., 2., c)
            }
        }
    } else {
        strip(-3., 0., -5., 6., 5., INK);
        strip(-3., 0., -5., 5., 3., steel);
        strip(-9., 0., 5., 0., 8., INK);
        strip(-8., 0., 5., 0., 6., steel);
        strip(-7., -2., 4., -2., 1., ICE);
        strip(-8., 1., 3., 1., 3., shadow);
        strip(-7., 0., -2., 0., 1.5, c);
        match k {
            arm_id::SUNSPOT => {
                strip(-6., -3., 6., -3., 2., c);
                strip(0., 0., 8., 0., 4., GOLD);
                strip(1., 0., 8., 0., 1., shadow);
                strip(7., -2., 7., 2., 1.5, ICE);
                stud(-2., 0., 2., GOLD);
                stud(-2., 0., 1., ICE)
            }
            arm_id::BUCKSHOT => {
                for h in [-2., 2.] {
                    strip(1., h, 11., h, 3.5, INK);
                    strip(2., h, 11., h, 2., DIM);
                    strip(8., h, 11., h, 2., c);
                }
                strip(-2., 2., 4., 2., 3., c);
                for x in [0., 2.] {
                    strip(x, 1., x - 1., 3., 1., shadow)
                }
                strip(-8., 0., -11., 3., 4., c)
            }
            arm_id::LIVE_WIRE => {
                for j in 0..3 {
                    let x = j as f32 * 3. - 2.;
                    strip(x, -4., x, 4., 2., c);
                    strip(x, -2., x, 1., 1., ICE)
                }
                for h in [-1., 1.] {
                    strip(4., h, 10., h * 4., 2., DIM);
                    stud(10., h * 4., 1.5, c)
                }
                stud(8., 0., 2., ICE)
            }
            arm_id::LONGSHOT => {
                strip(-9., 0., -12., 3., 4., steel);
                strip(-5., -5., 3., -5., 3., DIM);
                strip(2., -7., 2., -3., 2., c);
                strip(-3., 0., 15., 0., 5., INK);
                strip(-3., 0., 15., 0., 1.5, c);
                for h in [-2., 2.] {
                    strip(2., h, 13., h, 1.5, DIM);
                    strip(11., h, 15., h, 1.5, c)
                }
                for x in [-6., -3., 0.] {
                    strip(x, 2., x + 1., -1., 1.5, c)
                }
            }
            arm_id::FIREWORK => {
                strip(-9., 0., 9., 0., 11., INK);
                strip(-9., 0., 9., 0., 9., steel);
                strip(-7., 0., 7., 0., 7., c);
                strip(-5., -2., 4., -2., 1.4, ICE);
                for x in [-7., 6., 9.] {
                    strip(x, -5., x, 5., 2., DIM)
                }
                stud(-1., 0., 3., shadow);
                stud(-1., 0., 1.7, GOLD)
            }
            arm_id::NEEDLER => {
                strip(-1., 0., 2., 6., 3., c);
                strip(3., 0., 11., 0., 3., steel);
                strip(5., 0., 12., 0., 1., c);
                strip(-6., -4., 2., -4., 3., c);
                for x in [-4., 0., 4.] {
                    strip(x, -4., x, 1., 1., shadow)
                }
                strip(-2., 0., 4., 0., 1., ICE)
            }
            _ => {
                for h in [-1.0_f32, 0., 1.] {
                    let q = pt(5. - h.abs() * 2., h * 3.);
                    gem(q, d * 7. + n * h * 2., 4. * s, 0x3ebdff, 1.);
                    gem(q, d * 6. + n * h * 2., 2. * s, c, 1.)
                }
                stud(-4., 0., 2., CY)
            }
        }
    }
}

fn weapon_color(k: usize) -> u32 {
    match k {
        arm_id::LANCER => CY,
        arm_id::COLD_SNAP => 0x54beff,
        _ => ARMS[k].c,
    }
}
impl Art {
    pub fn rig(&self, s: &Run) {
        for b in &s.rigs {
            let k = b.k;
            let c = weapon_color(k);
            let q = s.p + dir(b.orbit) * b.radius;
            let kick = (b.fire / animation_time(k)).max(0.).powi(4);
            let flash = (1. - (animation_time(k) - b.fire) * 10.).max(0.);
            if flash > 0. && !melee(k) {
                let d = dir(b.aim);
                let tip = s.p + d * (b.radius + 7.);
                let size = match k {
                    arm_id::BUCKSHOT => 22.,
                    arm_id::LONGSHOT => 26.,
                    arm_id::NEEDLER => 9.,
                    _ => 14.,
                };
                self.glow(tip, size * 1.4, c, flash * 0.94);
                for j in -2..=2 {
                    let r = dir(b.aim + j as f32 * 0.52);
                    spike(
                        tip,
                        r * (size * flash.sqrt() / (1. + 0.58 * (j as f32).abs())),
                        5. * flash,
                        c,
                        flash,
                    );
                }
                gem(tip, d * size * flash * 0.6, 5. * flash, ICE, flash);
            }
            self.glow(q, 10., c, 0.27 + 0.25 * kick);
            weapon(k, q, b.facing, 0.82 + kick * 0.12);
        }
    }
    pub fn projectile(&self, b: &Shot) {
        let p = b.p;
        let k = b.k;
        let c = weapon_color(k);
        let d = b.v.normalize_or_zero();
        let n = d.perp();
        let len = match k {
            arm_id::SUNSPOT => 24.,
            arm_id::BUCKSHOT => 16.,
            arm_id::LONGSHOT => 110.,
            arm_id::FIREWORK => 42.,
            arm_id::NEEDLER => 21.,
            arm_id::RIPTIDE => 39.,
            _ => 30.,
        };
        let l = (b.age * b.v.length()).min(len);
        let trail = |w, color, alpha| spike(p, -d * l, w, color, alpha);
        let pt = |x: f32, y: f32| p + d * x + n * y;
        self.glow(
            p,
            if matches!(k, arm_id::LONGSHOT | arm_id::FIREWORK | arm_id::RIPTIDE) {
                19.
            } else {
                10.
            },
            c,
            0.76,
        );
        match k {
            arm_id::SUNSPOT => {
                trail(4., OR, 0.83);
                gem(p - d * 3., d * 8., 4., GOLD, 1.);
                gem(p - d * 2., d * 6., 2., ICE, 1.)
            }
            arm_id::BUCKSHOT => {
                trail(3.5, c, 0.92);
                gem(p, d * 4., 4., GOLD, 1.);
                disk(p, 1.5, ICE, 1.)
            }
            arm_id::LONGSHOT => {
                trail(12., PUR, 0.23);
                trail(5., PUR, 0.96);
                trail(2., ICE, 1.);
                for h in [-1., 1.] {
                    line(pt(-l * 0.86, 6. * h), pt(0., 2. * h), 1., PINK, 0.72);
                    for j in 0..3 {
                        let x = -l * (0.14 + 0.24 * j as f32);
                        line(pt(x - 4., h * 7.), pt(x, 0.), 1.4, ICE, 0.9)
                    }
                }
                gem(p, d * 10., 5., ICE, 1.);
                gem(p, n * 11., 2., PUR, 1.)
            }
            arm_id::FIREWORK => {
                for j in 0..8 {
                    let u = j as f32 / 8.;
                    let q = pt(-l * u, (b.age * 34. - 7. * u).sin() * 4. * u);
                    disk(
                        q,
                        3. + u * 3.,
                        if j < 3 { OR } else { RED },
                        0.52 * (1. - u),
                    );
                    if j % 2 == 0 {
                        disk(q + n * (6. * u), 1.2, GOLD, 1. - u)
                    }
                }
                trail(6., GOLD, 0.9);
                gem(p, d * 9., 9., RED, 1.);
                gem(p, d * 6., 5., ICE, 1.);
                for h in [-1., 1.] {
                    spike(pt(-6., h * 4.), d * 6. - n * 3. * h, 3., GOLD, 1.)
                }
            }
            arm_id::NEEDLER => {
                trail(3., GREEN, 0.7);
                for h in [-1., 1.] {
                    line(pt(-5., 2. * h), pt(3., 0.), 1.4, GREEN, 1.)
                }
                gem(p, d * 6., 2., ICE, 1.);
                disk(pt(-l * 0.78, (b.age * 54.).sin() * 2.), 1., GREEN, 0.9)
            }
            arm_id::RIPTIDE => {
                let a = b.age * 28.;
                for h in [-1., 1.] {
                    spike(pt(-2., h * 5.), -d * l - n * h * 4., 5., PINK, 0.56);
                    arc(p, 10., a + h * PI * 0.5, 2.35, 1.3, PINK, 0.97)
                }
                weapon(k, p, a, 1.)
            }
            _ => {
                trail(5., CY, 0.44);
                gem(p, d * 9., 7., c, 1.);
                draw_triangle(pt(9., 0.), pt(-3., -3.5), pt(-6., 1.), col(ICE, 1.));
                for h in [-1., 1.] {
                    gem(pt(-l * 0.59, h * 3.), d * 2.5, 2., ICE, 0.93)
                }
            }
        }
    }
    pub fn lightning(&self, f: &Effect) {
        let a = f.t / f.ttl;
        let span = f.v - f.p;
        let n = span.normalize_or_zero().perp();
        let m = (span.length() / 8.).clamp(4., 24.) as usize;
        let mut q = f.p;
        let seed = (a * 5.).floor() * 7.9 + q.x;
        for i in 1..=m {
            let u = i as f32 / m as f32;
            let off = (seed + i as f32 * 19.53 + i.pow(2) as f32).sin();
            let b = f.p + span * u + n * off * 6. * (PI * u).sin();
            line(q, b, 7. * a, CY, a * 0.21);
            line(q, b, 3.3 * a, CY, a);
            line(q, b, 1.2, ICE, a.sqrt());
            if i % 3 == 1 && i < m {
                let br = q + n * off.signum() * 8. + span * 0.035;
                line(q, br, 1.3, CY, a);
                spike(br, n * off * 8. + span * 0.05, 1.6, ICE, a);
            }
            q = b
        }
        self.glow(q, 14., CY, a);
        gem(q, vec2(0., 10. * a), 3., ICE, a)
    }

    pub fn sweep(&self, f: &Effect) {
        let k = f.n as usize;
        let a = f.t / f.ttl;
        let u = 1. - a;
        let p = f.p;
        let c = weapon_color(k);
        let d = dir(f.a);
        let r = f.r;
        let flip = f.v.y;
        match k {
            arm_id::FAULT_LINE => {
                let radius = r * (1. - a.powi(4));
                for j in 0..12 {
                    let v = dir(f.a + j as f32 * TAU / 12.);
                    let tip = p + v * radius;
                    let q = p + v * radius * 0.55 + v.perp() * (j as f32 * 4.2).sin() * 7.;
                    line(p + v * 15., q, 2.3, c, a * 0.74);
                    line(q, tip, 1.6, GOLD, a);
                    spike(tip, -v * (6. + (j % 4) as f32 * 3.), 5. * a, OR, a);
                    arc(p, radius, f.a + j as f32 * TAU / 12., 0.43, 5. * a, OR, a);
                    let chip = tip + v * 6. - Vec2::Y * (u * PI).sin() * 14.;
                    fill(chip.x, chip.y, 3., 3., GOLD, a)
                }
                arc(p, radius * 0.92, 0., TAU, 1.6, ICE, a);
                self.glow(p + d * 24., 38., OR, a * a)
            }
            arm_id::LANCER => {
                let tip = p + d * r * swing(u + 0.12);
                let n = d.perp();
                spike(tip, -d * r * 0.82, 11. * a, CY, a * 0.7);
                spike(tip, -d * r * 0.72, 4. * a, ICE, a);
                for h in [-1., 1.] {
                    line(p + d * 25. + n * h * 10., tip, 1.2, CY, a);
                    spike(tip - d * 18. + n * h * 7., d * 20. - n * h * 7., 4., ICE, a);
                    for i in 1..=3 {
                        let q = tip - d * (20. + i as f32 * 12.);
                        line(q + n * h * 8. - d * 5., q, 1.8, ICE, a)
                    }
                }
                self.glow(tip, 16., CY, a)
            }
            arm_id::HALO => {
                let r = r * (1. - 0.8 * a.powi(4));
                arc(p, r, 0., TAU, 1.5, ICE, a);
                arc(p, r - 3., 0., TAU, 4., c, a * 0.63);
                for j in 0..12 {
                    let b = f.a + TAU * j as f32 / 12. + u * 0.68;
                    let q = p + dir(b) * r;
                    arc(p, r * 0.8, b - u * 1.6, 0.32, 2., PUR, a);
                    gem(q, dir(b) * 7., 7., c, a);
                    gem(q, dir(b) * 5., 3., ICE, a);
                    if j % 2 == 0 {
                        self.glow(q, 15., c, a * 0.7)
                    }
                }
            }
            _ => {
                // A sharp leading edge pulls the tapered outer ribbons around the arc.
                let span = f.v.x;
                let end = swing(u + 0.09);
                let start = (u * 1.32 - 0.39).max(0.);
                let bands = match k {
                    arm_id::MOON_EDGE => 1,
                    arm_id::RED_THREAD => 2,
                    _ => 3,
                };
                for j in 0..bands {
                    let at = |v: f32| {
                        let b = f.a + flip * (span * (2. * v - 1.) - j as f32 * 0.1);
                        let radius = r - j as f32 * 7. - (1. - v) * 6.;
                        dir(b) * radius
                    };
                    for i in 0..30 {
                        let l = i as f32 / 30.;
                        let h = (i + 1) as f32 / 30.;
                        let pt = |x| at(start + (end - start) * x);
                        let width = |x: f32| {
                            (PI * x).sin().max(0.).sqrt()
                                * if k == arm_id::MOON_EDGE { 10. } else { 4. }
                                * a.sqrt()
                        };
                        let b = pt(l);
                        let e = pt(h);
                        let q = p + b;
                        let z = p + e;
                        let b0 = q - b.normalize_or_zero() * width(l);
                        let e0 = z - e.normalize_or_zero() * width(h);
                        let color = col(c, a * 0.9);
                        draw_triangle(q, z, b0, color);
                        draw_triangle(b0, z, e0, color);
                        line(q, z, 1.6, ICE, a);
                        if k == arm_id::MOON_EDGE {
                            line(q + b * 0.069, z + e * 0.069, 1., c, a);
                            draw_triangle(p + b * 0.36, b0, e0, col(CY, 0.16 * a));
                            draw_triangle(p + b * 0.36, p + e * 0.36, e0, col(CY, 0.16 * a))
                        }
                        if i % 5 == 0 {
                            let chip = q + b * 0.17 * u;
                            spike(chip, b.perp() * flip * 0.13, 2.5, c, a)
                        }
                    }
                    let tip = p + at(end);
                    self.glow(tip, 19., c, a);
                    gem(tip, at(end).perp() * 0.2, 4., ICE, a)
                }
            }
        }
    }
    pub fn impact(&self, f: &Effect) {
        let a = f.t / f.ttl;
        let k = f.n as usize;
        let p = f.p;
        let axis = f.a
            + match k {
                arm_id::MOON_EDGE | arm_id::RED_THREAD | arm_id::STING => 1.12,
                arm_id::COLD_SNAP => 0.72,
                _ => 0.,
            };
        let c = weapon_color(k);
        self.glow(p, f.r * 1.4, c, a);
        for j in 0..if k == arm_id::COLD_SNAP { 6 } else { 4 } {
            let v = dir(axis
                + j as f32
                    * if k == arm_id::COLD_SNAP {
                        PI / 3.
                    } else {
                        PI / 2.
                    });
            let reach = f.r * if j % 2 == 0 { 1.2 } else { 0.67 };
            let q = p + v * (1. - a) * reach;
            spike(q, v * reach * a, 4.5 * a, c, a);
            spike(q, v * reach * a * 0.76, 2.7 * a, ICE, a)
        }
        disk(p, f.r * 0.3 * a, ICE, a)
    }
    pub fn detonation(&self, f: &Effect) {
        let a = f.t / f.ttl;
        let r = f.r * (1. - a.powi(4));
        self.glow(f.p, 68., OR, a);
        for j in 0..11 {
            let d = dir(TAU * j as f32 / 11.);
            let p = f.p + d * r * (0.44 + 0.18 * (j as f32 * 4.).cos());
            let size = (6. + (j % 4) as f32 * 3.) * a;
            disk(p, size + 2., RED, a * 0.85);
            disk(p, size, OR, a);
            disk(p - d * 2., size * 0.7, GOLD, a);
            spike(f.p + d * r, -d * 24. * a, 6. * a, GOLD, a)
        }
        gem(f.p, Vec2::X * r * 1.4, 8. * a, ICE, a);
        disk(f.p, 15. * a, ICE, a)
    }
}
