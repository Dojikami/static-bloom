//! Enemy attacks run on the simulation clock. Locked bearings, projectile ages
//! and hazard countdowns keep the warnings synchronized during Bloom and pauses.
use crate::{
    arsenal::{gem, spike},
    art::{arc, disk, line, Art},
    data::*,
    game::*,
};
use macroquad::prelude::{vec2, Vec2};
use std::f32::consts::{PI, TAU};

const HOT: u32 = 0xff234b;
const EMBER: u32 = 0xff7541;
const ROSE: u32 = 0xff99bd;
const PLATE: u32 = 0x573351;
const STEEL: u32 = 0xaba2c2;

fn chevron(p: Vec2, d: Vec2, r: f32, c: u32, a: f32) {
    for h in [-1., 1.] {
        line(p - d * r * 0.6 + d.perp() * h * r, p, 1.5, c, a)
    }
}
fn cross(p: Vec2, r: f32, c: u32, a: f32) {
    for d in [Vec2::X, Vec2::Y] {
        line(p - d * r, p + d * r, 1.6, c, a)
    }
}
fn flare(p: Vec2, d: Vec2, r: f32, c: u32, a: f32) {
    gem(p, d * r, 3.3, c, a);
    gem(p, d.perp() * r * 0.58, 1.8, ICE, a);
    disk(p, 1.7, ICE, a)
}
fn badge(art: &Art, p: Vec2) {
    gem(p, Vec2::Y * 8., 15., HOT, 1.);
    gem(p, Vec2::Y * 6.8, 13., INK, 1.);
    art.center(p.x, p.y - 3.5, 1., ICE, "!")
}
impl Art {
    pub fn danger(&self, z: &Zone, quiet: bool) {
        let u = 1. - (z.t / z.kind.windup()).clamp(0., 1.);
        let fade = (1. + z.t / 0.19).clamp(0., 1.);
        if z.kind == Hazard::Rail {
            self.lane(z, u, fade, quiet);
            return;
        }
        let p = z.p;
        let r = z.r;
        let tone = match z.kind {
            Hazard::Slam | Hazard::Mine => EMBER,
            Hazard::Mark => PINK,
            _ => RED,
        };
        if z.t > 0. {
            // The solid rim is the actual footprint. Only the broken ring contracts.
            disk(p, r, HOT, 0.08 + 0.13 * u);
            arc(p, r, 0., TAU, 2.6, INK, 0.86);
            arc(p, r, 0., TAU, 1.3, RED, 1.);
            for j in 0..8 {
                let a = j as f32 * TAU / 8.;
                let d = dir(a);
                let q = p + d * r;
                if j % 2 == 0 {
                    chevron(q - d * 3., -d, 4., tone, 1.);
                    arc(p, r - 2.5, a - 0.19, 0.38, 2., tone, 0.95)
                } else {
                    line(q - d * 3., q + d * 2., 1.6, ROSE, 0.95)
                }
                arc(
                    p,
                    5. + (r - 6.) * (1. - u),
                    a + u * 1.8,
                    0.51,
                    1.2,
                    ICE,
                    0.58 + 0.37 * u,
                )
            }
            self.glow(p, 16. + 17. * u, HOT, 0.22 + u * 0.47);
            if z.kind == Hazard::Mine {
                for j in 0..6 {
                    let d = dir(j as f32 * PI / 3. + u * 2.);
                    gem(p + d * 11., d * 3.5, 4., EMBER, 1.)
                }
            } else if z.kind == Hazard::Mark {
                for h in [-1., 1.] {
                    let b = p + Vec2::X * h * (10. + (1. - u) * 4.);
                    spike(b, vec2(h * 6., -10.), 4., PINK, 0.9)
                }
            }
            badge(self, p);
        } else {
            let a = fade;
            let radius = r * (1. - a * a * 0.73);
            self.glow(p, r * 1.55, tone, if quiet { 0.42 * a } else { 0.85 * a });
            disk(p, r, HOT, a * 0.19);
            arc(p, r, 0., TAU, 2. * a, tone, a);
            arc(p, radius, 0., TAU, 2.4 * a, ICE, a);
            if matches!(z.kind, Hazard::Strike | Hazard::Mark) {
                let up = Vec2::NEG_Y * (p.y - 31.);
                spike(p, up, 26. * a, HOT, a * 0.56);
                spike(p, up, 10. * a, tone, a);
                spike(p, up, 4. * a, ICE, a)
            }
            for j in 0..12 {
                let d = dir(TAU * j as f32 / 12. + 0.13);
                let q = p + d * radius;
                let length = if j % 2 == 0 { 15. } else { 7. };
                spike(q, -d * length, 5. * a, tone, a);
                gem(q + d * (1. - a) * length, d * 3., 2.5, ICE, a);
                if z.kind == Hazard::Slam {
                    let b = p + d * r * 0.55 + d.perp() * (j as f32 * 4.).sin() * 5.;
                    line(p, b, 2., tone, a);
                    line(b, p + d * r, 1.3, ICE, a)
                }
            }
            flare(p, Vec2::X, r * a, tone, a)
        }
    }

    // Paired ceiling/floor emitters, with a moving pulse between the contacts.
    fn lane(&self, z: &Zone, u: f32, fade: f32, quiet: bool) {
        let x = z.p.x;
        let at = |dx: f32, y: f32| vec2(x + dx, y);
        let fired = z.t <= 0.;
        let heat = if fired { fade } else { u * u };
        let r = z.r;
        let charge = 0.26 + 0.74 * heat;
        for h in [-1., 1.] {
            let dx = h * r;
            line(at(dx, 42.), at(dx, 319.), 2.8, INK, 0.82 * fade);
            line(at(dx, 42.), at(dx, 319.), 1., RED, fade);
            for j in 0..13 {
                let y = 52. + j as f32 * 21.;
                line(at(dx, y), at(dx - h * 3.5, y + 5.), 1.6, RED, 0.84 * fade);
            }
        }
        if !fired {
            for j in 0..12 {
                let y = 52. + j as f32 * 22.;
                gem(at(0., y), Vec2::Y * 8., 1.7, RED, 0.48 + u * 0.38)
            }
            // The two streams tighten around the center before the discharge.
            for h in [-1., 1.] {
                for j in 0..6 {
                    let f = ((j as f32 + u * 3.) / 6.).fract();
                    let y = 180. + h * 125. * (1. - f);
                    let q = at(h * (1. - u) * 6., y);
                    chevron(
                        q,
                        Vec2::NEG_Y * h,
                        5.,
                        if j % 3 == 0 { ICE } else { RED },
                        0.51 + 0.45 * u,
                    );
                    self.glow(q, 14., HOT, charge * 0.68)
                }
                let dx = h * (r - 3.) * (1. - 0.9 * u);
                line(at(dx, 46.), at(dx, 315.), 1.6, HOT, charge * 0.92)
            }
            badge(self, at(0., z.p.y.clamp(66., 294.)));
        } else {
            let a = fade;
            let seed = (a * 10.).floor() + x;
            for j in 0..16 {
                let y = 42. + j as f32 * 18.;
                self.glow(at(0., y), 30., HOT, a * if quiet { 0.46 } else { 0.85 });
            }
            for h in [-1., 1.] {
                let mut prev = at(0., 45.);
                for i in 1..=26 {
                    let j = i as f32;
                    let f = j / 26.;
                    let q = at(
                        h * (7. + (seed + h * j * 4.3 + j * j).sin() * 6.) * (PI * f).sin() * a,
                        45. + f * 270.,
                    );
                    line(prev, q, 5. * a, RED, 0.67 * a);
                    line(prev, q, 1.4, ROSE, a);
                    if i % 3 == 0 {
                        let chip = q + vec2(h * (9. + (1. - a) * 19.), -j.sin() * 6.);
                        spike(chip, vec2(-h * 6., 4.), 2., EMBER, a)
                    }
                    prev = q
                }
            }
            for (w, c) in [(18., HOT), (9., ROSE), (4., ICE)] {
                let amp = if quiet { 0.62 } else { 1. };
                gem(at(0., 180.), Vec2::Y * 138., w * a * amp, c, a);
                line(at(0., 42.), at(0., 319.), w * 0.33 * a * amp, c, a)
            }
        }
        for (y, d) in [(39., Vec2::Y), (321., Vec2::NEG_Y)] {
            let p = at(0., y);
            let point = |i: f32, j: f32| p + Vec2::X * i + d * j;
            line(point(-18., -4.), point(18., -4.), 8., INK, fade);
            line(point(-15., -4.), point(15., -4.), 4., PLATE, fade);
            for h in [-1., 1.] {
                let b = point(h * (12. - u * 3.), 1.);
                let q = b + d * 10.;
                line(b - d * 5., q, 8., INK, fade);
                line(b - d * 4., q, 5., STEEL, fade);
                line(b, q, 3., PLATE, fade);
                for j in 0..3 {
                    let a = b + d * (j as f32 * 3.);
                    line(
                        a - Vec2::X * 2.,
                        a + Vec2::X * 2.,
                        1.6,
                        if u * 3. >= j as f32 { RED } else { INK },
                        fade,
                    )
                }
                spike(q, d * 5. - Vec2::X * h * 2., 4., EMBER, fade)
            }
            let b = p + d * 5.;
            disk(b, 7., INK, fade);
            disk(b, 5., RED, fade);
            self.glow(b, 13. + heat * 22., HOT, fade);
            flare(b, d, 6. + heat * 14., ROSE, fade);
        }
    }

    // Draw under the sprites so a long sight line cannot obscure the runner.
    pub fn approach(&self, e: &Enemy, player: Vec2) {
        let p = e.p;
        let r = e.r;
        let d = e.aim;
        if d != Vec2::ZERO && e.k == 9 {
            let u = 1. - (e.cd / SIGHT_LOCK).clamp(0., 1.);
            for i in 0..e.barrels() {
                let v = dir(d.to_angle() + e.spread(i));
                let q = p + v * 14.;
                // Keep distinct gaps even in the last frame before release.
                for j in 0..26 {
                    let b = q + v * (j as f32 * 27. + (u * 54.) % 27.);
                    let end = b + v * (10. + u * 6.);
                    line(b, end, 2.6, HOT, 0.18 + u * 0.21);
                    line(b, end, 1., RED, 0.79 + u * 0.21);
                    if j % 3 == 0 {
                        chevron(end + v * 2., v, 3.5, ROSE, 0.4 + u * 0.54)
                    }
                }
                if i == e.barrels() / 2 {
                    let mark = p + v * (player - p).dot(v).clamp(24., 640.);
                    for h in [-1., 1.] {
                        let b = mark + v * h * (29. - 10. * u);
                        let n = v.perp() * 5.;
                        for side in [-1., 1.] {
                            let q = b + n * side;
                            line(q, q - v * h * 3., 1.5, ROSE, 0.92);
                            line(q, q + n * side, 1.5, RED, 1.)
                        }
                    }
                }
            }
            badge(self, p - Vec2::Y * (r + 13.))
        } else if d != Vec2::ZERO {
            let n = d.perp();
            let side = r * 0.86;
            if e.cd > 0. {
                let u = 1. - e.cd / RUSH_LOCK;
                let len = e.rush_speed() * RUSH_TIME;
                let end = p + d * len;
                for h in [-1., 1.] {
                    let offset = n * h * side;
                    spike(p + offset, end - p, 2.5, RED, 0.86);
                    line(p + offset, end + offset, 1., HOT, 0.55);
                    for j in 0..3 {
                        let v = dir(d.to_angle() + PI + h * (0.3 + j as f32 * 0.41));
                        spike(p + v * (r + 4.), v * (11. + 13. * u), 3., EMBER, u)
                    }
                }
                for j in 0..5 {
                    let f = (j as f32 * 0.2 + u * 0.59).fract();
                    let q = p + d * (r + 6. + f * (len - r - 14.));
                    chevron(q, d, side * 0.76, RED, 0.38 + 0.57 * u);
                    chevron(q + d * 2., d, side * 0.45, ROSE, u * 0.85)
                }
                chevron(end, d, side, ICE, 0.92);
                arc(p, r + 3., -PI * 0.5, TAU * u, 1.8, EMBER, 1.);
                badge(self, p - Vec2::Y * (r + 14.))
            } else {
                let len = (-e.cd * e.rush_speed()).min(62.);
                for j in (1..=3).rev() {
                    let f = j as f32 * 0.29;
                    self.actor(
                        e.k,
                        p - d * len * f,
                        2.39 * r,
                        d.x < 0.,
                        0.,
                        false,
                        0.37 * (1. - f),
                    )
                }
                for h in [-1., 1.] {
                    let q = p + n * h * side;
                    spike(q, -d * len, 6., HOT, 0.91);
                    spike(q, -d * len * 0.8, 2., ROSE, 0.94);
                    let blade = p + d * r * 1.57;
                    spike(q, blade - q, 5., RED, 1.);
                    line(q, blade, 1.3, ICE, 1.);
                    spike(q + n * h * 3., -d * len * 0.58, 1.8, EMBER, 0.92)
                }
                self.glow(p, r * 2., RED, 0.71)
            }
        }
        if e.k >= 13 {
            let period = e.volley_period();
            let charge = (1. - (period - e.age % period) / 0.58).max(0.);
            let flash = e.recoil / 0.21;
            let tone = match e.k {
                13 => EMBER,
                14 => PINK,
                _ => GOLD,
            };
            let start = (player - p).to_angle() + e.age * 0.75;
            let count = e.barrels();
            if charge > 0. || flash > 0. {
                let a = charge.max(flash);
                let radius = r + 5. + charge * 5. + (1. - flash) * flash * 30.;
                for j in 0..count {
                    let v = dir(start + j as f32 * TAU / count as f32);
                    let q = p + v * radius;
                    gem(q, v * (2. + a * 3.), 3.8, tone, a);
                    disk(q, 1., ICE, a);
                    if flash > 0. {
                        spike(q, v * 10. * flash, 4., HOT, flash)
                    }
                }
                arc(p, radius, start, TAU, 1., RED, a * 0.72);
                self.glow(p, r * 2., tone, a * 0.5)
            }
        }
    }

    pub fn hostile_rig(&self, e: &Enemy, player: Vec2) {
        let p = e.p;
        let r = e.r;
        let gap = player - p;
        let d = if e.aim == Vec2::ZERO {
            gap.normalize_or_zero()
        } else {
            e.aim
        };
        let n = d.perp();
        let hit = (e.contact / 0.22).clamp(0., 1.);
        let near = (1. - (gap.length() - r - 6.) / 22.).clamp(0., 1.);
        let snap = (hit * PI).sin();
        match e.k {
            9 => {
                let kick = e.recoil / 0.21;
                let u = (1. - e.cd / SIGHT_LOCK).clamp(0., 1.);
                let b = p + d * (r + 1. - 3. * kick);
                for h in [-1., 1.] {
                    let q = b + n * h * (3.4 - u * 1.8);
                    line(q - d * 4., q + d * 6., 3.6, INK, 1.);
                    line(q - d * 3., q + d * 5., 1.9, STEEL, 1.);
                    line(q, q + d * 5., 1.1, RED, 1.);
                    spike(q + d * 4., d * 4. - n * h, 2., ROSE, 1.);
                }
                let tip = b + d * 6.;
                self.glow(tip, 9. + u * 11., RED, u * 0.87);
                gem(tip, d * (2. + 5. * u), 3. + u * 2., HOT, 1.);
                disk(tip, 1. + u, ICE, 1.);
                if kick > 0. {
                    flare(tip, d, 18. * kick, EMBER, kick)
                }
            }
            10 if e.cd < 0.47 && gap.length() < 42. => {
                let u = 1. - (e.cd / 0.46).max(0.);
                self.glow(p, 20., HOT, 0.42 + u * 0.55);
                for j in 0..4 {
                    let a = PI * 0.5 * j as f32 + u * PI;
                    arc(p, r + 3., a, 1.16, 1.7, EMBER, 1.);
                    spike(p + dir(a) * (r + 3.), dir(a) * 6., 3., RED, 1.)
                }
                disk(p, 2. + u * 2., ICE, 0.84)
            }
            12 => {
                let u = (1. - e.cd / 0.44).clamp(0., 1.);
                let a = u.max(e.recoil / 0.24);
                for h in [-1., 1.] {
                    let q = p + vec2(h * (r + 2. + a * 4.), -2. - 3. * a);
                    gem(q, Vec2::Y * 4., 5., GREEN, 0.8);
                    if a > 0. {
                        self.glow(q, 12., GREEN, a);
                        cross(q, 3., ICE, a);
                        arc(
                            p,
                            15. + u * 3.,
                            e.age * 5. + h * PI * 0.5,
                            1.42,
                            1.3,
                            GREEN,
                            a,
                        )
                    }
                }
            }
            11 if e.aim != Vec2::ZERO => {
                for h in [-1., 1.] {
                    let q = p + n * h * r * 0.76;
                    let v = d * (if e.cd > 0. { 8. } else { 16. }) + n * h * 4.;
                    spike(q, v, 4., RED, 1.);
                    line(q, q + v, 1.2, ICE, 1.)
                }
            }
            6..=8 if near > 0. || hit > 0. => {
                let a = near.max(hit);
                let q = p + d * (r + snap * 4.);
                match e.k {
                    6 => {
                        self.glow(q, 12., HOT, a);
                        gem(q, d * (3. + snap * 4.), 4., RED, a);
                        disk(q, 1.4, ICE, a)
                    }
                    7 => {
                        for h in [-1., 1.] {
                            let b = q + n * h * 5.;
                            spike(
                                b,
                                d * (4. + snap * 3.) - n * h * (2. + snap * 3.),
                                3.,
                                ROSE,
                                a,
                            )
                        }
                    }
                    _ => {
                        for h in [-1., 1.] {
                            let b = q + n * h * 7. + d * (h * snap * 3.);
                            line(b - d * 5., b + d * 3., 7., INK, a);
                            line(b - d * 4., b + d * 2., 5., STEEL, a);
                            line(b - n * 2., b + n * 2., 2., EMBER, a)
                        }
                    }
                }
                if hit > 0. {
                    let a = d.to_angle() - 1.1 + (1. - hit) * 0.96;
                    arc(p, r + 6., a, 1.43, 2.5, RED, hit);
                    arc(p, r + 7., a, 1., 1.1, ICE, hit)
                }
            }
            _ => {}
        }
    }

    pub fn incoming(&self, b: &Shot) {
        let p = b.p;
        let d = b.v.normalize_or_zero();
        let n = d.perp();
        // Resolve the expanding boss ring into separate silhouettes as it opens.
        if b.source >= 13 && b.age < 0.21 {
            let a = b.age / 0.21;
            gem(p, d * (2. + a * 4.), 1. + a * 3., HOT, 1.);
            disk(p, 0.6 + a, ICE, 1.);
            return;
        }
        let fast = b.v.length_squared() > 120. * 120.;
        let len = (b.age * b.v.length()).min(if fast { 18. } else { 12. });
        let tone = match b.source {
            13 => EMBER,
            14 => PINK,
            15 => GOLD,
            _ => ROSE,
        };
        self.glow(p, 12., HOT, 0.83);
        spike(p, -d * len, 6.8, HOT, 0.67);
        spike(p, -d * (len * 0.86), 2.6, tone, 0.84);
        disk(p, 4.8, INK, 1.);
        disk(p, 3.8, HOT, 1.);
        match b.source {
            9 => {
                gem(p, d * 7., 5., RED, 1.);
                gem(p, d * 5.5, 2.8, ICE, 1.);
                chevron(p - d * 3., d, 3., EMBER, 1.)
            }
            13 => {
                let a = b.age * 7.;
                for j in 0..3 {
                    let a = a + TAU * j as f32 / 3.;
                    arc(p, 4.6, a, 1.4, 1.4, EMBER, 1.)
                }
                disk(p, 2.8, GOLD, 1.);
                disk(p, 1.5, ICE, 1.)
            }
            14 => {
                for h in [-1., 1.] {
                    let q = p + n * h * (3. + (b.age * 15.).sin());
                    spike(
                        q,
                        -d * (if fast { 8. } else { 5. }) + n * h * 2.,
                        3.3,
                        PINK,
                        1.,
                    );
                    line(q, p + d * 3., 1.2, ROSE, 1.)
                }
                gem(p, d * if fast { 5. } else { 3. }, 4., ICE, 1.)
            }
            _ => {
                let v = dir(b.age * 5.);
                for axis in [v, v.perp()] {
                    gem(p, axis * 5.7, 2.9, GOLD, 1.)
                }
                disk(p, 2.7, HOT, 1.);
                disk(p, 1.6, ICE, 1.)
            }
        }
    }
    pub fn shatter(&self, f: &Effect) {
        let a = f.t / f.ttl;
        let d = dir(f.a);
        let p = f.p;
        self.glow(p, 16., f.c, a);
        arc(p, 3. + (1. - a) * 9., f.a + 1.8, 2.68, 2. * a, f.c, a);
        for j in -2i32..=2 {
            let v = dir(f.a + PI + j as f32 * 0.69);
            let chip = p + v * (1. - a) * (11. + (j % 2).abs() as f32 * 5.);
            gem(chip, v * (1. + a * 2.), 2., f.c, a)
        }
        flare(p, d.perp(), 10. * a, ICE, a)
    }
    pub fn heal_wave(&self, f: &Effect) {
        let a = f.t / f.ttl;
        let r = f.r * (1. - a * a);
        for j in 0..8 {
            let angle = j as f32 * PI / 4.;
            arc(f.p, r, angle + 0.11, 0.56, 1.6, GREEN, a);
            let q = f.p + dir(angle) * r;
            cross(q, 3., GREEN, a.sqrt());
            disk(q, 1., ICE, a)
        }
        self.glow(f.p, 24., GREEN, a)
    }
}
