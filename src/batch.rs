//! Keep the arena in painter order while combining flat geometry and sprites.
//! The white pixel, glow, font and cast share one texture. A change of texture
//! otherwise costs Macroquad another retained pair of streaming buffers.
use macroquad::prelude::{self as m, vec2, Color, Mesh, Rect, Texture2D, Vec2, Vertex};
use std::{cell::RefCell, f32::consts::TAU};

const VERTICES: usize = 4096;
const INDICES: usize = 10240;
pub fn config(c: m::Conf) -> macroquad::conf::Conf {
    macroquad::conf::Conf {
        draw_call_vertex_capacity: VERTICES,
        draw_call_index_capacity: INDICES,
        ..c.into()
    }
}

struct Batch {
    mesh: Mesh,
    texel: Vec2,
    solid: Vec2,
    ring: [Vec2; 20],
}
impl Batch {
    fn new() -> Self {
        Self {
            mesh: Mesh {
                vertices: Vec::with_capacity(VERTICES),
                indices: Vec::with_capacity(INDICES),
                texture: None,
            },
            texel: Vec2::ZERO,
            solid: Vec2::ZERO,
            ring: std::array::from_fn(|i| Vec2::from_angle(i as f32 / 20. * TAU)),
        }
    }
    fn flush(&mut self) {
        if self.mesh.indices.is_empty() {
            return;
        }
        m::draw_mesh(&self.mesh);
        self.mesh.vertices.clear();
        self.mesh.indices.clear();
    }
    // Flush between whole shapes, never in the middle of one. Macroquad's
    // geometry limit is exclusive, including for a single submitted mesh.
    fn reserve(&mut self, v: usize, i: usize) -> u16 {
        if self.mesh.vertices.len() + v >= VERTICES || self.mesh.indices.len() + i >= INDICES {
            self.flush()
        }
        self.mesh.vertices.len() as u16
    }
    #[inline]
    fn point(&mut self, p: Vec2, uv: Vec2, c: Color) {
        self.mesh
            .vertices
            .push(Vertex::new(p.x, p.y, 0., uv.x, uv.y, c))
    }
    fn quad(&mut self, points: [Vec2; 4], uv: [Vec2; 4], c: Color) {
        let i = self.reserve(4, 6);
        for (p, t) in points.into_iter().zip(uv) {
            self.point(p, t, c)
        }
        self.mesh
            .indices
            .extend_from_slice(&[i, i + 1, i + 2, i, i + 2, i + 3]);
    }
    fn fan(&mut self, p: Vec2, r: Vec2, n: usize, c: Color) {
        let i = self.reserve(1 + n, 3 * n);
        self.point(p, self.solid, c);
        let stride = self.ring.len() / n;
        for j in 0..n {
            self.point(p + r * self.ring[j * stride], self.solid, c);
            self.mesh.indices.extend_from_slice(&[
                i,
                i + 1 + j as u16,
                i + 1 + ((j + 1) % n) as u16,
            ]);
        }
    }
}
thread_local! {static BATCH:RefCell<Batch>=RefCell::new(Batch::new());}

pub fn begin(atlas: &Texture2D, white: Vec2) {
    BATCH.with_borrow_mut(|b| {
        debug_assert!(b.mesh.texture.is_none());
        b.texel = Vec2::ONE / atlas.size();
        b.solid = white * b.texel;
        b.mesh.texture = Some(atlas.clone());
    })
}
pub fn flush() {
    BATCH.with_borrow_mut(Batch::flush)
}
pub fn finish() {
    BATCH.with_borrow_mut(|b| {
        b.flush();
        b.mesh.texture = None;
    })
}
#[inline]
fn submit(draw: impl FnOnce(&mut Batch)) -> bool {
    BATCH.with_borrow_mut(|b| {
        if b.mesh.texture.is_none() {
            return false;
        }
        draw(b);
        true
    })
}
fn corners(p: Vec2, size: Vec2) -> [Vec2; 4] {
    [p, p + vec2(size.x, 0.), p + size, p + vec2(0., size.y)]
}
pub fn sprite(atlas: &Texture2D, src: Rect, pos: Vec2, size: Vec2, c: Color, flip: bool) {
    if !submit(|b| {
        let mut uv = corners(vec2(src.x, src.y) * b.texel, vec2(src.w, src.h) * b.texel);
        if flip {
            uv.swap(0, 1);
            uv.swap(2, 3)
        }
        b.quad(corners(pos, size), uv, c)
    }) {
        m::draw_texture_ex(
            atlas,
            pos.x,
            pos.y,
            c,
            m::DrawTextureParams {
                source: Some(src),
                dest_size: Some(size),
                flip_x: flip,
                ..Default::default()
            },
        )
    }
}
pub fn rectangle(p: Vec2, size: Vec2, c: Color) {
    if !submit(|b| b.quad(corners(p, size), [b.solid; 4], c)) {
        m::draw_rectangle(p.x, p.y, size.x, size.y, c)
    }
}
pub fn segment(p: Vec2, q: Vec2, w: f32, c: Color) {
    if !submit(|b| {
        let v = q - p;
        let n = v.perp().normalize_or_zero() * (w * 0.5);
        b.quad([p + n, p - n, q - n, q + n], [b.solid; 4], c)
    }) {
        m::draw_line(p.x, p.y, q.x, q.y, w, c)
    }
}
pub fn draw_triangle(p: Vec2, q: Vec2, r: Vec2, c: Color) {
    if !submit(|b| {
        let i = b.reserve(3, 3);
        for pt in [p, q, r] {
            b.point(pt, b.solid, c)
        }
        b.mesh.indices.extend_from_slice(&[i, i + 1, i + 2]);
    }) {
        m::draw_triangle(p, q, r, c)
    }
}
pub fn oval(p: Vec2, r: Vec2, c: Color) {
    if !submit(|b| b.fan(p, r, 20, c)) {
        m::draw_ellipse(p.x, p.y, r.x, r.y, 0., c)
    }
}
pub fn diamond(p: Vec2, r: f32, c: Color) {
    if !submit(|b| b.fan(p, Vec2::splat(r), 4, c)) {
        m::draw_poly(p.x, p.y, 4, r, 0., c)
    }
}

#[test]
fn consecutive_primitives_keep_separate_indices() {
    let mut b = Batch::new();
    b.quad(corners(Vec2::ZERO, Vec2::ONE), [Vec2::ZERO; 4], m::WHITE);
    for sides in [4, 20] {
        let base = b.mesh.vertices.len() as u16;
        let start = b.mesh.indices.len();
        b.fan(Vec2::ZERO, Vec2::ONE, sides, m::WHITE);
        let tris = &b.mesh.indices[start..];
        assert_eq!(tris.len(), sides * 3);
        assert_eq!(tris.last(), Some(&(base + 1)));
        for t in tris.as_chunks::<3>().0 {
            assert_eq!(t[0], base);
            assert!(t[1] > base && t[2] > base);
            assert!(t.iter().all(|&i| (i as usize) < b.mesh.vertices.len()));
        }
    }
    assert_eq!(b.mesh.vertices.len(), 30);
    assert_eq!(b.mesh.indices.len(), 78);
}
