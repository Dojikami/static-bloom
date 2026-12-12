#[path = "batch.rs"]
pub(crate) mod batch;
use crate::{data::*, game::*, profile::Save};
pub use batch::config;
use m::{vec2, Color, DrawTextureParams, Image, Rect, Texture2D, Vec2, WHITE};
use macroquad::prelude as m;
use std::f32::consts::{PI, TAU};
pub fn col(c: u32, a: f32) -> Color {
    Color::new(
        (c >> 16) as u8 as f32 / 255.,
        (c >> 8) as u8 as f32 / 255.,
        c as u8 as f32 / 255.,
        a.clamp(0., 1.),
    )
}
pub fn fill(x: f32, y: f32, w: f32, h: f32, c: u32, a: f32) {
    batch::rectangle(vec2(x, y), vec2(w, h), col(c, a))
}
pub fn rect(x: f32, y: f32, w: f32, h: f32, c: u32) {
    fill(x, y, w, h, c, 1.)
}
pub fn line(p: Vec2, b: Vec2, w: f32, c: u32, a: f32) {
    batch::segment(p, b, w, col(c, a))
}
pub fn disk(p: Vec2, r: f32, c: u32, a: f32) {
    batch::oval(p, Vec2::splat(r), col(c, a))
}
pub fn arc(p: Vec2, r: f32, start: f32, span: f32, w: f32, c: u32, a: f32) {
    let n = (span.abs() * r * 0.36).clamp(4., 80.) as i32;
    let da = span / n as f32;
    let mut prev = p + dir(start) * r;
    for i in 1..=n {
        let next = p + dir(start + i as f32 * da) * r;
        line(prev, next, w, c, a);
        prev = next;
    }
}
pub fn panel(x: f32, y: f32, w: f32, h: f32, c: u32) {
    fill(x, y, w, h, 0x090f20, 0.96);
    m::draw_rectangle_lines(x, y, w, h, 1.4, col(c, 0.53));
    rect(x, y, 13., 1.5, c);
    rect(x, y, 1.5, 5., c);
    rect(x + w - 12., y + h - 1., 12., 1., c)
}
pub fn bar(x: f32, y: f32, w: f32, h: f32, v: f32, c: u32) {
    rect(x, y, w, h, 0x27304a);
    rect(x, y, (w * v.clamp(0., 1.)).round(), h, c)
}
/// Source rectangles in cast.png, indexed by the same IDs as the roster.
pub const ACTOR_RECTS: [(u32, u32, u32, u32); NAMES.len()] = [
    (43, 30, 224, 279),
    (318, 14, 268, 296),
    (660, 13, 232, 296),
    (954, 29, 279, 281),
    (43, 318, 224, 307),
    (337, 316, 249, 308),
    (638, 379, 285, 202),
    (958, 376, 286, 226),
    (17, 643, 287, 264),
    (316, 638, 268, 270),
    (640, 647, 282, 268),
    (943, 635, 259, 279),
    (12, 969, 281, 244),
    (297, 925, 325, 317),
    (625, 920, 319, 324),
    (946, 919, 301, 324),
];

/// Five-bit rows for the game's pixel lettering and the field guide.
pub fn glyph(ch: u8) -> [u8; 7] {
    match ch {
        b'A' => [14, 17, 17, 31, 17, 17, 17],
        b'B' => [30, 17, 17, 30, 17, 17, 30],
        b'C' => [15, 16, 16, 16, 16, 16, 15],
        b'D' => [30, 17, 17, 17, 17, 17, 30],
        b'E' => [31, 16, 16, 30, 16, 16, 31],
        b'F' => [31, 16, 16, 30, 16, 16, 16],
        b'G' => [15, 16, 16, 23, 17, 17, 15],
        b'H' => [17, 17, 17, 31, 17, 17, 17],
        b'I' => [31, 4, 4, 4, 4, 4, 31],
        b'J' => [7, 2, 2, 2, 2, 18, 12],
        b'K' => [17, 18, 20, 24, 20, 18, 17],
        b'L' => [16, 16, 16, 16, 16, 16, 31],
        b'M' => [17, 27, 21, 21, 17, 17, 17],
        b'N' => [17, 25, 25, 21, 19, 19, 17],
        b'O' => [14, 17, 17, 17, 17, 17, 14],
        b'P' => [30, 17, 17, 30, 16, 16, 16],
        b'Q' => [14, 17, 17, 17, 21, 18, 13],
        b'R' => [30, 17, 17, 30, 20, 18, 17],
        b'S' => [15, 16, 16, 14, 1, 1, 30],
        b'T' => [31, 4, 4, 4, 4, 4, 4],
        b'U' => [17, 17, 17, 17, 17, 17, 14],
        b'V' => [17, 17, 17, 17, 17, 10, 4],
        b'W' => [17, 17, 17, 21, 21, 27, 17],
        b'X' => [17, 17, 10, 4, 10, 17, 17],
        b'Y' => [17, 17, 10, 4, 4, 4, 4],
        b'Z' => [31, 1, 2, 4, 8, 16, 31],
        b'0' => [14, 17, 19, 21, 25, 17, 14],
        b'1' => [4, 12, 4, 4, 4, 4, 14],
        b'2' => [30, 1, 1, 14, 16, 16, 31],
        b'3' => [30, 1, 1, 14, 1, 1, 30],
        b'4' => [2, 6, 10, 18, 31, 2, 2],
        b'5' => [31, 16, 16, 30, 1, 1, 30],
        b'6' => [14, 16, 16, 30, 17, 17, 14],
        b'7' => [31, 1, 2, 2, 4, 4, 4],
        b'8' => [14, 17, 17, 14, 17, 17, 14],
        b'9' => [14, 17, 17, 15, 1, 1, 14],
        b'+' => [0, 4, 4, 31, 4, 4, 0],
        b'-' => [0, 0, 0, 31, 0, 0, 0],
        b'%' => [25, 25, 2, 4, 8, 19, 19],
        b'/' => [1, 1, 2, 4, 8, 16, 16],
        b'.' => [0, 0, 0, 0, 0, 6, 6],
        b':' => [0, 6, 6, 0, 6, 6, 0],
        b'!' => [4, 4, 4, 4, 4, 0, 4],
        b'?' => [14, 17, 1, 2, 4, 0, 4],
        b'[' => [14, 8, 8, 8, 8, 8, 14],
        b']' => [14, 2, 2, 2, 2, 2, 14],
        b'>' => [0, 16, 8, 4, 8, 16, 0],
        b'<' => [0, 1, 2, 4, 2, 1, 0],
        b'=' => [0, 0, 31, 0, 31, 0, 0],
        b'$' => [4, 15, 20, 14, 5, 30, 4],
        b'*' => [0, 21, 14, 31, 14, 21, 0],
        b',' => [0, 0, 0, 0, 6, 6, 4],
        b'|' => [4; 7],
        _ => [0; 7],
    }
}
pub struct Art {
    pub title: Texture2D,
    pub deck: [Texture2D; 3],
    atlas: Texture2D,
    font_y: f32,
    glow_rect: Rect,
    white: Vec2,
}
impl Art {
    pub fn load() -> Self {
        let load = |bytes: &[u8]| {
            let t = Texture2D::from_file_with_format(bytes, None);
            t.set_filter(m::FilterMode::Nearest);
            t
        };
        // Keep the original sprite coordinates. Place text, a solid texel and
        // a high-resolution glow in a new strip under the cast.
        let mut pixels =
            Image::from_file_with_format(include_bytes!("../assets/cast.png"), None).unwrap();
        let base = pixels.height as u32;
        pixels.height += 256;
        pixels
            .bytes
            .resize(pixels.width as usize * pixels.height as usize * 4, 0);
        pixels.set_pixel(780, base, WHITE);
        for ch in 32..96 {
            for (y, row) in glyph(ch).iter().enumerate() {
                for x in 0..5 {
                    if row & (16 >> x) != 0 {
                        pixels.set_pixel(ch as u32 * 8 + x, base + y as u32, WHITE)
                    }
                }
            }
        }
        for y in 0..256 {
            for x in 0..256 {
                let offset = vec2(x as f32 + 0.5, y as f32 + 0.5) / 4. - Vec2::splat(32.5);
                pixels.set_pixel(
                    800 + x,
                    base + y,
                    col(ICE, (1. - offset.length() / 32.).max(0.).powf(2.35)),
                );
            }
        }
        let atlas = Texture2D::from_image(&pixels);
        atlas.set_filter(m::FilterMode::Nearest);
        Self {
            title: load(include_bytes!("../assets/title.png")),
            deck: [
                load(include_bytes!("../assets/deck.png")),
                load(include_bytes!("../assets/ion.png")),
                load(include_bytes!("../assets/palace.png")),
            ],
            atlas,
            font_y: base as f32,
            white: vec2(780.5, base as f32 + 0.5),
            glow_rect: Rect::new(800., base as f32, 256., 256.),
        }
    }
    pub fn backdrop(&self, t: &Texture2D, c: u32) {
        m::draw_texture_ex(
            t,
            0.,
            0.,
            col(c, 1.),
            DrawTextureParams {
                dest_size: Some(vec2(640., 360.)),
                ..Default::default()
            },
        )
    }
    pub fn glow(&self, p: Vec2, r: f32, c: u32, a: f32) {
        batch::sprite(
            &self.atlas,
            self.glow_rect,
            p - Vec2::splat(r),
            Vec2::splat(2. * r),
            col(c, a),
            false,
        )
    }
    pub fn text(&self, x: f32, y: f32, s: f32, c: u32, msg: &str) {
        for (i, ch) in msg.bytes().enumerate() {
            if ch == 32 {
                continue;
            }
            let src = Rect::new(ch.to_ascii_uppercase() as f32 * 8., self.font_y, 5., 7.);
            let pos = vec2(
                (x * 2.).round() * 0.5 + i as f32 * 6. * s,
                (y * 2.).round() * 0.5,
            );
            batch::sprite(&self.atlas, src, pos, vec2(5., 7.) * s, col(c, 1.), false)
        }
    }
    pub fn center(&self, x: f32, y: f32, s: f32, c: u32, msg: &str) {
        self.text(x - (msg.len() as f32 * 6. - 1.) * s / 2., y, s, c, msg)
    }
    pub fn right(&self, x: f32, y: f32, s: f32, c: u32, msg: &str) {
        self.text(x - (msg.len() as f32 * 6. - 1.) * s, y, s, c, msg)
    }
    pub fn logo(&self, x: f32, y: f32, t: f32) {
        for (i, (msg, s, c)) in [("STATIC", 7., ICE), ("BLOOM", 8.4, GOLD)]
            .into_iter()
            .enumerate()
        {
            for off in [2., 0.] {
                for (n, ch) in msg.bytes().enumerate() {
                    for (r, row) in glyph(ch).iter().enumerate() {
                        let ypos = y + i as f32 * 55. + r as f32 * s;
                        let glitch = if (t * 0.36).fract() < 0.026 && r == 2 {
                            5.
                        } else {
                            0.
                        };
                        for b in 0..5 {
                            if row & (16 >> b) != 0 {
                                let xpos = x
                                    + (n * 6 + b) as f32 * s
                                    + ((6 - r) as f32 * s * 0.22).round()
                                    + glitch;
                                rect(
                                    xpos + off,
                                    ypos + off,
                                    s + 2.,
                                    s + 0.2,
                                    if off > 0. { RED } else { c },
                                );
                            }
                        }
                    }
                }
            }
        }

        rect(x - 8., y + 79., 104., 1.5, INK);
        rect(x + 195., y + 34., 66., 1., INK)
    }
    #[allow(clippy::too_many_arguments)]
    pub fn actor(
        &self,
        k: usize,
        p: Vec2,
        size: f32,
        flip: bool,
        stride: f32,
        flash: bool,
        alpha: f32,
    ) {
        let (x, y, w, h) = ACTOR_RECTS[k];
        let (x, y, w, h) = (x as f32, y as f32, w as f32, h as f32);
        let scale = size / h.max(w);
        let width = (w * scale * 2.).round() / 2.;
        let ht = (h * scale * 2.).round() / 2.;
        let hover = matches!(k, 5 | 6 | 12 | 14);
        let bob = if hover {
            stride * 1.6
        } else {
            -stride.abs() * size * 0.052
        };
        let top = (p.y - ht * 0.5 + bob).round();
        let left = (p.x - width * 0.5).round();
        let cut = if hover { 1. } else { 0.77 };
        let tint = if flash {
            Color::new(2.5, 2.5, 2.5, alpha)
        } else {
            Color::new(1., 1., 1., alpha)
        };
        let part = |sx, sy, sw, sh, ox, oy, dw, dh| {
            batch::sprite(
                &self.atlas,
                Rect::new(sx, sy, sw, sh),
                vec2(ox, oy),
                vec2(dw, dh),
                tint,
                flip,
            )
        };
        if !hover {
            for i in 0..2 {
                let lift = (1. - 2. * i as f32) * stride;
                let high = (ht * (1. - cut) - bob - size * 0.105 * lift.max(0.)).max(1.);
                part(
                    x + if flip { 1. - i as f32 } else { i as f32 } * w * 0.5,
                    y + h * cut,
                    w * 0.5,
                    h * (1. - cut),
                    left + i as f32 * width * 0.5 + (lift * size * 0.035).round(),
                    top + ht * cut - 0.5,
                    width * 0.5,
                    high + 0.5,
                )
            }
        }
        part(x, y, w, h * cut, left, top, width, ht * cut)
    }
    pub fn rain(&self, t: f32, amount: usize) {
        let mut rng = Rng(250);
        for _ in 0..amount {
            let speed = rng.unit() * 110. + 85.;
            let p = vec2(
                (rng.unit() * 650. - t * speed * 0.22).rem_euclid(650.),
                (rng.unit() * 380. + t * speed) % 380. - 10.,
            );
            line(p, p + vec2(-0.012, 0.055) * speed, 0.55, 0x87baff, 0.19)
        }
        for i in 0..amount / 7 {
            let q = rng.unit() * 60. + t * (0.9 + rng.unit());
            let p = vec2(
                (rng.unit() * 665. - t * 23. + q.sin() * 8.).rem_euclid(665.),
                (rng.unit() * 374. + t * 15. + q.cos() * 9.).rem_euclid(374.),
            );
            let d = dir(q) * if i % 2 == 0 { 1.6 } else { 1. };
            line(p - d, p + d, 1.4, 0xff638e, 0.74);
            rect(p.x, p.y, 1., 1., 0xffbaca)
        }
    }
}
pub use crate::arsenal::weapon;
impl Art {
    pub fn fight(&self, s: &Run, t: f32, save: &Save) {
        self.backdrop(&self.deck[s.encounter().area], 0xffffff);
        self.rain(t, 92);
        for i in 0..24 {
            let q = (t * 1.4 + i as f32 * 0.232).fract();
            let p = vec2(40. + (i * 179 % 552) as f32, 54. + (i * 103 % 255) as f32);
            m::draw_ellipse_lines(p.x, p.y, 5. * q, 2. * q, 0., 0.6, col(CY, (1. - q) * 0.24))
        }
        batch::begin(&self.atlas, self.white);
        if s.held < 1. && s.timer > 4. && s.phase != Phase::Clear {
            let p = s.tap;
            self.glow(p, 44., GOLD, 0.23);
            arc(p, 28., 0., TAU, 1., GOLD, 0.6);
            arc(p, 28., -PI / 2., TAU * s.held, 3., GOLD, 1.);
            for j in 0..4 {
                let a = t + j as f32 * PI / 2.;
                arc(p, 24., a, 0.35, 1.5, GOLD, 1.)
            }
            self.center(p.x, p.y - 4., 1., GOLD, "TAP");
            if s.wave == 1 {
                self.center(p.x, p.y + 32., 1., GOLD, "STAND INSIDE")
            }
        }
        for z in &s.zones {
            self.danger(z, save.quiet)
        }
        for e in &s.enemies {
            if e.age >= 0. {
                self.approach(e, s.p)
            }
        }
        for x in &s.drops {
            let p = x.p + vec2(0., (x.age * 5.).sin());
            let c = if x.med { GREEN } else { CY };
            self.glow(p, 9., c, 0.38);
            if x.med {
                rect(p.x - 5., p.y - 5., 10., 10., INK);
                rect(p.x - 4., p.y - 1., 8., 3., c);
                rect(p.x - 1., p.y - 4., 3., 8., c)
            } else {
                batch::diamond(p, 3.5, col(INK, 1.));
                batch::diamond(p, 2.3, col(c, 0.96));
                rect(p.x - 1., p.y - 1., 1., 1., ICE)
            }
        }
        for f in &s.fx {
            if f.k == 6 {
                self.actor(s.hero, f.p, 27., f.a < 0., 0., false, f.t / f.ttl * 0.36)
            }
        }
        for e in &s.enemies {
            let p = e.p;
            if e.age < 0. {
                let r = 6. - e.age * 12.;
                arc(p, r, 0., TAU, 0.8, RED, 0.85);
                for a in [-1., 1.] {
                    line(p - vec2(3., 3. * a), p + vec2(3., 3. * a), 1.5, RED, 1.)
                }
                continue;
            }
            let r = e.r;
            batch::oval(p + Vec2::Y * r, vec2(r * 1.12, r * 0.4), col(INK, 0.77));
            if e.elite || e.k >= FIRST_BOSS {
                self.glow(p, r * 2.6, GOLD, 0.48);
                arc(p, r + 3., t, TAU, 1., GOLD, 0.77)
            }
            if e.chill > 0. {
                self.glow(p, 25., CY, 0.67)
            }
            self.actor(
                e.k,
                p,
                r * 2.39,
                if e.aim != Vec2::ZERO {
                    e.aim.x < 0.
                } else {
                    e.p.x > s.p.x
                },
                if e.aim != Vec2::ZERO && e.cd > 0. {
                    0.
                } else {
                    (e.id as f32 + e.age * 12.).sin()
                },
                e.hit > 0.04,
                1.,
            );
            self.hostile_rig(e, s.p);
            if e.toxic > 0. {
                disk(p + vec2(-4., -r), 2., GREEN, 1.)
            }
            if e.hp < e.max && e.k < FIRST_BOSS {
                bar(
                    p.x - r,
                    p.y - r - 5.,
                    r * 2.,
                    1.5,
                    e.hp / e.max,
                    if e.elite { GOLD } else { RED },
                )
            }
        }
        let p = s.p;
        if s.cores[1] {
            let q = s.drone();
            self.glow(q, 15., CY, 0.5);
            disk(q, 7., INK, 1.);
            arc(q, 6., t, TAU, 1.5, CY, 1.);
            for j in [-1., 1.] {
                line(q + vec2(8. * j, -3.), q + vec2(8. * j, 3.), 2., CY, 1.)
            }
            disk(q, 3., CY, 1.)
        }
        self.glow(p, 32., if s.bloom > 0. { PINK } else { CY }, 0.34);
        batch::flush();
        m::draw_ellipse(p.x, p.y + 12., 13., 4., 0., col(INK, 0.83));
        m::draw_ellipse_lines(p.x, p.y + 12., 14., 5., 0., 1., col(CY, 0.84));
        if s.inv > 0. {
            arc(p, 16., 0., TAU, 1.5, CY, 0.74)
        }
        if s.bloom > 0. {
            for i in 0..6 {
                arc(p, 23., t * 5. + i as f32 * PI / 3., 0.6, 2., PINK, 1.)
            }
        }
        self.actor(
            s.hero,
            p,
            28.,
            s.face < 0.,
            s.walk.sin(),
            s.red > 0.18,
            if s.inv > 0. && (t * 16.).sin() < 0. {
                0.72
            } else {
                1.
            },
        );
        self.rig(s);
        let pin = p - vec2(0., 22.);
        batch::draw_triangle(
            pin - vec2(4., 1.),
            pin + vec2(4., -1.),
            pin + vec2(0., 3.),
            col(GOLD, 1.),
        );
        for b in &s.shots {
            if b.k != HOSTILE_SHOT {
                self.projectile(b)
            }
        }
        for f in &s.fx {
            let a = f.t / f.ttl;
            let p = f.p;
            let c = f.c;
            match f.k {
                0 => line(p, p + f.v * 0.034, 1.5, c, a),
                1 => {
                    arc(p, f.r * (1. - a * a), 0., TAU, 2. * a + 0.5, c, a);
                    if f.r > 40. {
                        disk(p, f.r * (1. - a * a), c, a * 0.14)
                    }
                }
                3 => self.lightning(f),
                4 => self.sweep(f),
                5 => self.detonation(f),
                7 => self.impact(f),
                8 => self.heal_wave(f),
                9 => self.shatter(f),
                _ => {}
            }
        }
        if save.numbers {
            use std::fmt::Write;
            let mut num = String::with_capacity(12);
            for f in s.fx.iter().filter(|f| f.k == 2 && f.t > 0.18 * f.ttl) {
                num.clear();
                write!(num, "{}", f.n).unwrap();
                let size = if f.r == 2. { 1.5 } else { 1. };
                let p = f.p - Vec2::Y * 4.;
                for offset in [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y] {
                    self.center(p.x + offset.x, p.y + offset.y, size, INK, &num);
                }
                self.center(p.x, p.y, size, f.c, &num)
            }
        }
        // Keep incoming hazards legible over even a four-slot volley.
        for b in s.shots.iter().filter(|b| b.k == HOSTILE_SHOT) {
            self.incoming(b)
        }
        batch::finish();
        if s.red > 0. && !save.quiet {
            for i in 0..8 {
                m::draw_rectangle_lines(
                    i as f32 * 2.,
                    i as f32 * 2.,
                    640. - i as f32 * 4.,
                    360. - i as f32 * 4.,
                    5.,
                    col(RED, s.red * 2. * (1. - i as f32 / 8.)),
                )
            }
        }
        if s.phase == Phase::Clear && s.transition < 41 {
            let r = s.clear_radius();
            let fade = 1. - s.transition as f32 / 41.;
            arc(s.p, r, 0., TAU, 2.8, CY, fade);
            arc(s.p, (r - 12.).max(0.), 0., TAU, 1.2, ICE, fade * 0.75);
            self.glow(s.p, 105., CY, fade * 0.48);
        }
        self.hud(s, save.show_fps);
        match s.phase {
            Phase::Ready => self.countdown(s),
            Phase::Clear => self.recap(s),
            Phase::Down => {
                let f = s.transition as f32 / DOWN_FRAMES as f32;
                let r = f.sqrt() * 83.;
                arc(s.p, r, 0., TAU, 2., RED, 1. - f);
                fill(0., 0., 640., 360., INK, f * f);
                if f > 0.33 {
                    let w = 165. * ((f - 0.33) * 5.).min(1.);
                    rect(320. - w, 179., w * 2., 2., RED);
                    if f > 0.49 {
                        self.center(320., 153., 2., RED, "LINK SEVERED")
                    }
                }
            }
            _ => {}
        }
    }
    fn countdown(&self, s: &Run) {
        let beat = (s.transition % TICKS_PER_SECOND) as f32 * STEP;
        let number = READY_SECONDS - s.transition / TICKS_PER_SECOND;
        let accent = if s.boss() { PINK } else { CY };
        let y = if s.p.y < 162. { 242. } else { 92. };
        let p = vec2(320., y);
        self.glow(p, 110., accent, 0.21);
        for side in [-1., 1.] {
            let edge = side * (39. + (1. - beat) * 6.);
            let end = side * 128.;
            line(p + vec2(edge, 0.), p + vec2(end, 0.), 1., accent, 0.8);
            for j in 0..READY_SECONDS {
                let q = p + vec2(side * (115. + j as f32 * 6.), 0.);
                line(
                    q - vec2(2., -4.),
                    q + vec2(2., -4.),
                    3.,
                    if j < number { accent } else { 0x33435a },
                    1.,
                );
            }
        }
        disk(p, 31., INK, 0.93);
        arc(p, 29., 0., TAU, 2., 0x33435a, 1.);
        arc(p, 29., -PI / 2., TAU * (1. - beat), 2.5, accent, 1.);
        let zoom = 4. + (1. - beat * 4.).max(0.) * 1.5;
        self.center(p.x, y - zoom * 3.5, zoom, GOLD, &number.to_string());
        self.center(
            320.,
            y - 45.,
            1.,
            ICE,
            &format!("{}    /    WAVE {:02}", AREAS[s.encounter().area], s.wave),
        );
        self.center(320., y + 37., 1.5, accent, s.encounter().name);
        let hint = if s.boss() {
            "DEFEAT THE BOSS AND SURVIVE"
        } else if s.wave == 1 {
            "WASD TO MOVE   /   AUTO FIRE"
        } else {
            "MOVE INTO POSITION"
        };
        self.center(320., y + 52., 1., DIM, hint);
        fill(
            0.,
            0.,
            640.,
            360.,
            INK,
            (1. - s.transition as f32 / 12.).max(0.),
        );
    }
    fn recap(&self, s: &Run) {
        let f = s.transition as f32;
        let enter = ((f - 15.) / 17.).clamp(0., 1.);
        let w = (1. - (1. - enter).powi(3)) * 190.;
        fill(0., 0., 640., 360., INK, enter * 0.49);
        if w > 0. {
            let accent = if s.boss() { GOLD } else { CY };
            fill(320. - w, 127., w * 2., 102., INK, 0.92);
            for y in [127., 228.] {
                rect(320. - w, y, w * 2., 1., accent);
                for j in 0..4 {
                    let dx = w + 4. + j as f32 * 5.;
                    for side in [-1., 1.] {
                        line(
                            vec2(320. + side * dx, y - 3.),
                            vec2(323. + side * dx, y + 4.),
                            2.,
                            accent,
                            0.8,
                        )
                    }
                }
            }
            if f >= 28. {
                self.center(
                    320.,
                    139.,
                    1.,
                    accent,
                    &format!("{}   //   WAVE {:02}", AREAS[s.encounter().area], s.wave),
                );
                self.center(
                    320.,
                    156.,
                    3.5,
                    ICE,
                    if s.wave == FINAL_WAVE {
                        "CITY LIBERATED"
                    } else if s.boss() {
                        "BOSS DEFEATED"
                    } else {
                        "WAVE CLEAR"
                    },
                );
            }
            if s.recap_ready() {
                let tally = format!(
                    "{} KILLS   /   +${} CASH   /   {} HP",
                    s.kills - s.opening_kills,
                    s.money - s.opening_cash,
                    s.hp.ceil()
                );
                self.center(320., 193., 1.5, GOLD, &tally);
                let next = match s.after_wave() {
                    AfterWave::Victory => "RUN COMPLETE",
                    AfterWave::Upgrade => "NEXT / SYSTEM UPGRADE",
                    AfterWave::Core => "NEXT / BOSS CORE",
                    AfterWave::Market => "NEXT / NIGHT MARKET",
                };
                self.center(320., 212., 1., DIM, next);
            }
        }
    }
    fn hud(&self, s: &Run, show_fps: bool) {
        fill(0., 0., 640., 31., INK, 0.92);
        fill(0., 330., 640., 30., INK, 0.95);
        rect(0., 30., 640., 1., 0x33435a);
        rect(0., 330., 640., 1., 0x33435a);
        self.actor(s.hero, vec2(17., 15.), 26., false, 0., false, 1.);
        self.text(
            37.,
            5.,
            1.,
            ICE,
            &format!("{} / {} HP", s.hp.max(0.).ceil(), s.max),
        );
        self.right(177., 5., 1., CY, &format!("LV {:02}", s.level));
        bar(
            37.,
            15.,
            141.,
            6.,
            s.hp / s.max,
            if s.hp < s.max * 0.3 { RED } else { GREEN },
        );
        bar(37., 24., 141., 2., s.xp as f32 / s.need() as f32, CY);
        self.text(206., 6., 1., DIM, "WAVE");
        self.text(206., 17., 1., ICE, &format!("{:02} / {FINAL_WAVE}", s.wave));
        let left = (s.duration() - s.timer).ceil().max(0.) as usize;
        self.center(
            320.,
            6.,
            2.5,
            if left < 6 { RED } else { GOLD },
            &format!("00:{:02}", left),
        );
        if (1..=3).contains(&left) && s.phase == Phase::Fight {
            let fraction = (s.duration() - s.timer).fract();
            for side in [-1., 1.] {
                let x = 320. + side * 48.;
                rect(x, 5., 2., 20. * fraction, RED);
                self.glow(vec2(x, 15.), 28., RED, fraction * 0.36)
            }
        }
        let (kills_x, cash_x, rig_x, spacing) = if show_fps {
            (375., 450., 458., 30.)
        } else {
            (387., 484., 505., 32.)
        };
        self.text(kills_x, 6., 1., DIM, "KILLS");
        self.text(kills_x, 17., 1., ICE, &format!("{:04}", s.kills));
        self.right(cash_x, 6., 1., GOLD, "CASH");
        self.right(cash_x, 17., 1., GOLD, &format!("$ {}", s.money));
        for i in 0..4 {
            let x = rig_x + i as f32 * spacing;
            rect(x, 3., 28., 24., 0x1a2438);
            if let Some(a) = s.rigs.get(i) {
                weapon(a.k, vec2(x + 13., 14.), -0.43, 1.);
                for j in 0..a.tier {
                    rect(x + 3. + j as f32 * 6., 24., 4., 1.5, GOLD)
                }
            } else {
                self.center(x + 14., 11., 1., DIM, "+")
            }
        }
        let cd = s.cool.max(0.);
        self.text(
            13.,
            341.,
            1.,
            if cd == 0. { CY } else { DIM },
            "SPACE / DASH",
        );
        bar(93., 342., 68., 5., 1. - cd / s.dash_time, CY);
        self.text(
            183.,
            341.,
            1.,
            if s.charge >= 100. { GOLD } else { PINK },
            if s.active(3) {
                "BLOOM LOCKED"
            } else if s.bloom > 0. {
                "BLOOM ACTIVE"
            } else if s.charge >= 100. {
                "E / UNLEASH!"
            } else {
                "E / BLOOM"
            },
        );
        bar(
            262.,
            342.,
            95.,
            5.,
            if s.bloom > 0. {
                s.bloom / s.bloom_duration()
            } else {
                s.charge / 100.
            },
            PINK,
        );
        if let Some(e) = s.enemies.iter().find(|e| e.k >= FIRST_BOSS) {
            self.text(387., 341., 1., RED, NAMES[e.k]);
            bar(459., 342., 163., 5., e.hp / e.max, RED)
        } else {
            self.right(
                623.,
                341.,
                1.,
                DIM,
                if s.wave == 1 {
                    "WASD MOVE   /   AUTO FIRE   /   ESC PAUSE"
                } else {
                    "HOLD LMB AIM    /    ESC PAUSE"
                },
            )
        }
        if s.risk && s.phase != Phase::Down {
            fill(241., 31., 158., 11., INK, 0.9);
            self.center(320., 33., 1., GOLD, RISKS[s.contract(s.wave)])
        }
        if s.phase == Phase::Fight && s.timer < 0.52 {
            let y = if s.p.y < 162. { 242. } else { 92. };
            self.glow(vec2(320., y), 54., CY, 0.57);
            self.center(320., y - 12., 3.5, ICE, "GO!");
        } else if s.phase == Phase::Fight && left == 0 && s.live_boss() {
            self.center(320., 45., 1., RED, "OVERTIME / KILL THE BOSS")
        }
    }
}
