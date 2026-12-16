// Static faceted meshes, one compact stream of visible roots per species.
use super::*;
use std::f32::consts::TAU;
const ARRAY: u32 = 0x8892;
extern "C" {
    fn glVertexAttribPointer(
        index: u32,
        size: i32,
        kind: u32,
        normalized: u8,
        stride: i32,
        offset: Ptr,
    );
    fn glVertexAttribDivisor(index: u32, divisor: u32);
    fn glEnableVertexAttribArray(index: u32);
    fn glDisableVertexAttribArray(index: u32);
    fn glDrawArraysInstanced(mode: u32, first: i32, count: i32, instances: i32);
}
type Point = [f32; 3];
type Vertex = [f32; 7];
// Position, rotation, variation, terrain height, species, slope, height multiplier (zero for legacy roots).
type Root = [f32; 8];
use crate::quality::Detail;
// Original 8 batches + 7 close meshes, then 4 woodland models at two LODs.
const WOODS: usize = 15;
const BATCHES: usize = WOODS + 8;
type Batches = [Vec<Root>; BATCHES];
#[path = "life.rs"]
mod life;
#[path = "models.rs"]
mod models;
#[cfg(test)]
fn test_detail(distance: i32) -> Detail {
    crate::quality::Settings {
        distance,
        foliage: 1,
        ..Default::default()
    }
    .resolve(100, 1088, 500)
    .detail
}
#[path = "islands.rs"]
mod islands;
pub(super) use islands::Pass;
#[path = "stream.rs"]
pub(super) mod stream;

fn triangle(dst: &mut Vec<Vertex>, a: Point, b: Point, c: Point, material: f32) {
    let sub = |p: Point| [p[0] - a[0], p[1] - a[1], p[2] - a[2]];
    let [x, y, z] = sub(b);
    let [u, v, w] = sub(c);
    for [i, j, k] in [a, b, c] {
        dst.push([
            i,
            j,
            k,
            y * w - z * v,
            z * u - x * w,
            x * v - y * u,
            material,
        ]);
    }
}

// Loft irregular rings around a leaning axis. Winding supplies flat face normals.
fn solid(dst: &mut Vec<Vertex>, sides: usize, material: f32, rings: &[[f32; 4]]) {
    let point = |i: usize, [x, y, z, r]: [f32; 4]| {
        let t = TAU * (i % sides) as f32 / sides as f32;
        let (s, c) = t.sin_cos();
        let radius = r * (1. + 0.12 * (3. * t + y).sin());
        [x + c * radius, y, z + s * radius * 0.88]
    };
    for pair in rings.windows(2) {
        for i in 0..sides {
            let (a, b) = (point(i, pair[0]), point(i + 1, pair[0]));
            let (c, d) = (point(i, pair[1]), point(i + 1, pair[1]));
            if pair[0][3] > 0. {
                triangle(dst, a, c, b, material);
            }
            if pair[1][3] > 0. {
                triangle(dst, b, c, d, material);
            }
        }
    }
}

fn meshes() -> (Vec<Vertex>, [i32; BATCHES + 1]) {
    let mut v = Vec::new();
    solid(
        &mut v,
        5,
        0.,
        &[
            [0., -0.65, 0., 0.34],
            [0.26, 2.4, 0., 0.21],
            [0., 4.7, 0., 0.09],
        ],
    );
    solid(
        &mut v,
        4,
        0.,
        &[[0.18, 1.9, 0., 0.15], [1.76, 3.65, 0., 0.08]],
    );
    for [x, y, z, r] in [
        [-0.42, 4.85, 0., 2.25],
        [1.63, 3.86, 0., 1.45],
        [-1.57, 4., 0.65, 1.32],
    ] {
        solid(
            &mut v,
            6,
            1.,
            &[
                [x, y - r * 0.65, z, 0.],
                [x, y - r * 0.32, z, r],
                [x + 0.12, y + r * 0.43, z, r * 0.8],
                [x, y + r * 0.78, z, 0.],
            ],
        );
    }
    solid(&mut v, 9, -1., &[[0., 0., 0., 0.], [0., 1., 0., 3.1]]);
    let rock = v.len() as i32;
    solid(
        &mut v,
        6,
        2.,
        &[
            [0., -0.48, 0., 0.84],
            [0., 0.16, 0., 1.],
            [0.18, 0.74, 0., 0.62],
            [0.27, 0.86, 0., 0.],
        ],
    );
    solid(
        &mut v,
        5,
        2.,
        &[
            [0.86, -0.33, 0.4, 0.4],
            [0.86, 0.1, 0.4, 0.5],
            [0.9, 0.45, 0.4, 0.],
        ],
    );
    solid(&mut v, 8, -2., &[[0., 0., 0., 0.], [0., 1., 0., 1.6]]);
    let grass = v.len() as i32;
    for i in 0..6 {
        let t = i as f32 * 2.4;
        let (s, c) = t.sin_cos();
        let x = c * 0.11;
        let z = s * 0.11;
        triangle(
            &mut v,
            [x - 0.035, -0.09, z],
            [x + 0.035, -0.09, z],
            [x * 2.25, 0.35 + 0.15 * (t * 1.6).cos(), z * 2.25],
            3.,
        );
    }
    let palm = v.len() as i32;
    solid(
        &mut v,
        5,
        0.,
        &[
            [0., -0.6, 0., 0.3],
            [0.09, 1.14, 0.14, 0.251],
            [0.21, 2.36, 0.18, 0.2],
            [0.58, 3.78, 0.08, 0.173],
            [0.9, 5.2, 0., 0.132],
        ],
    );
    // Folded fronds droop from the crown in alternating tiers.
    for i in 0..12 {
        let (s, c) = (i as f32 * 2.4).sin_cos();
        let leaf = |r: f32, y: f32, w: f32| [0.9 + c * r - w * s, y, s * r + w * c];
        let top = i % 2 == 0;
        let sweep = (i as f32 * 1.7).sin();
        let a = leaf(0., 5.1, 0.);
        let b = leaf(1.36, if top { 6.15 } else { 5.46 }, 0.13 * sweep);
        let t = leaf(
            if top { 2.45 } else { 3.23 } + 0.25 * sweep,
            if top { 5.6 } else { 3.95 } + 0.35 * sweep,
            0.38 * sweep,
        );
        for sign in [-1., 1.] {
            let edge = leaf(1.38, b[1] - 0.27, sign * 0.68);
            triangle(&mut v, a, b, edge, 1.);
            triangle(&mut v, b, t, edge, 1.);
        }
    }
    solid(&mut v, 8, -1., &[[0., 0., 0., 0.], [0., 1., 0., 2.6]]);
    let pine = v.len() as i32;
    solid(&mut v, 5, 0., &[[0., -0.75, 0., 0.31], [0., 6., 0., 0.12]]);
    for (y, r) in [(1.6, 2.2), (3.55, 1.85), (5.45, 1.42)] {
        solid(
            &mut v,
            7,
            1.,
            &[
                [0., y - 0.25, 0., 0.],
                [0., y, 0., r],
                [0., y + 3.65, 0., 0.],
            ],
        );
    }
    solid(&mut v, 8, -1., &[[0., 0., 0., 0.], [0., 1., 0., 2.75]]);
    let acacia = v.len() as i32;
    solid(
        &mut v,
        5,
        0.,
        &[
            [0., -0.7, 0., 0.39],
            [0.35, 2.6, 0., 0.23],
            [-1.6, 4.5, 0., 0.12],
        ],
    );
    solid(&mut v, 4, 0., &[[0.3, 2.2, 0., 0.21], [2.1, 4.2, 0., 0.12]]);
    for (x, y, r) in [(-1.4, 4.65, 3.1), (1.8, 4.23, 2.56)] {
        solid(
            &mut v,
            7,
            1.,
            &[
                [x, y - 0.5, 0., 0.],
                [x, y, 0., r],
                [x, y + 0.84, 0., r * 0.6],
                [x, y + 1., 0., 0.],
            ],
        );
    }
    solid(&mut v, 9, -1., &[[0., 0., 0., 0.], [0., 1., 0., 4.1]]);
    let cactus = v.len() as i32;
    solid(
        &mut v,
        6,
        1.,
        &[
            [0., -0.45, 0., 0.29],
            [0., 2.9, 0., 0.28],
            [0., 3.2, 0., 0.],
        ],
    );
    for (x, y) in [(-0.65, 1.85), (0.68, 2.4)] {
        solid(
            &mut v,
            5,
            1.,
            &[
                [0., 0.85, 0., 0.19],
                [x, 1.14, 0., 0.21],
                [x, y, 0., 0.19],
                [x, y + 0.2, 0., 0.],
            ],
        );
    }
    solid(&mut v, 6, -1., &[[0., 0., 0., 0.], [0., 1., 0., 1.2]]);
    let distant = v.len() as i32;
    // Camera-facing trunk and faceted crown. No alpha texture or overdraw quad.
    triangle(&mut v, [-0.38, -1., 0.], [0.38, -1., 0.], [0., 5., 0.], 4.);
    for sign in [-1., 1.] {
        let edge = [sign * 2.6, 4., 0.];
        triangle(&mut v, [0., 2.4, 0.], edge, [0., 6.6, 0.], 5.);
        triangle(&mut v, edge, [sign * 1.75, 5.94, 0.], [0., 6.6, 0.], 5.);
    }
    let mut offsets = [0; BATCHES + 1];
    offsets[..8].copy_from_slice(&[0, rock, grass, palm, pine, acacia, cactus, distant]);
    for index in 0..7 {
        offsets[8 + index] = v.len() as i32;
        models::detailed(&mut v, index);
    }
    for k in 0..8 {
        offsets[WOODS + k] = v.len() as i32;
        models::woodland(&mut v, 9 + k % 4, k >= 4);
    }
    offsets[BATCHES] = v.len() as i32;
    (v, offsets)
}

fn hash(x: i32, y: i32, seed: u32) -> u32 {
    let mut h = (x as u32).wrapping_mul(1597334677) ^ (y as u32).wrapping_mul(3812015801) ^ seed;
    h = (h ^ (h >> 16)).wrapping_mul(2246822519);
    h ^ (h >> 13)
}

#[derive(Clone, Copy, PartialEq)]
struct View {
    position: [f32; 2],
    east_scale: f32,
    direction: [f32; 2],
    half_width: f32,
}

#[derive(Default)]
pub(super) struct Scatter {
    life: life::Life,
    pub(super) islands: islands::Islands,
    air: [i32; 5],
    shader: u32,
    buffers: [u32; BATCHES + 1],
    revision: u32,
    uploaded: Option<(View, f32, Detail)>,
    offsets: [i32; BATCHES + 1],
    stream: stream::Stream,
    batches: Batches,
    previous: Batches,
    view: i32,
    origin: [i32; 2],
    angles: i32,
    sun: i32,
    time: i32,
    ranges: i32,
}
impl Scatter {
    pub(super) fn clear_world(&mut self) {
        self.uploaded = None;
        self.stream = Default::default();
    }
    pub unsafe fn init(&mut self) -> bool {
        let id = program(
            grounded!("palette.glsl", "scatter.vert"),
            include_str!("scatter.frag"),
        );
        if id == 0 || !self.islands.init() || !self.life.init() {
            return false;
        }
        self.shader = id;
        self.air = Air::slots(id);
        glUseProgram(id);
        let loc = |s: &std::ffi::CStr| glGetUniformLocation(id, s.as_ptr().cast());
        self.view = loc(c"view");
        self.angles = loc(c"angles");
        self.sun = loc(c"sun");
        self.time = loc(c"wind");
        self.ranges = loc(c"ranges");
        self.origin = [loc(c"origin"), loc(c"eyeGround")];
        glUniform1i(loc(c"isles"), 5);
        glUniform1i(loc(c"terrain"), 1);
        glUniform1i(loc(c"ridges"), 2);
        let (vertices, offsets) = meshes();
        self.offsets = offsets;
        self.uploaded = None;
        glGenBuffers(self.buffers.len() as i32, self.buffers.as_mut_ptr());
        glBindBuffer(ARRAY, self.buffers[0]);
        glBufferData(
            ARRAY,
            (vertices.len() * size_of::<Vertex>()) as isize,
            vertices.as_ptr() as Ptr,
            0x88e4,
        );
        true
    }
    pub unsafe fn draw(
        &mut self,
        cam: &Camera,
        view: [f32; 4],
        detail: Detail,
        angles: [f32; 4],
        sun: [f32; 3],
        time: f32,
        air: Air,
        set_origin: impl Fn([i32; 2]),
    ) {
        let [x, y, eye, _] = view;
        let [s, c, sn, cs] = angles;
        if planet::home() {
            self.islands
                .draw(cam, view, angles, sun, air, time, Pass::Solid, &set_origin);
        }
        self.life
            .draw(view, angles, sun, air, time, detail, &set_origin);
        if eye >= 215. {
            return;
        }
        let scene = View {
            position: [cam.yaw * 100000., cam.pitch * 100000.],
            east_scale: cam.pitch.cos(),
            direction: [sn, cs],
            half_width: x / (c - s.abs() * y).max(0.5),
        };
        // Motion changes visibility. Lighting and wind only need new uniforms.
        let key = (scene, eye, detail);
        let revision = foundations::revision();
        let changed = self.uploaded != Some(key) || self.revision != revision;
        self.revision = revision;
        let compare = self
            .uploaded
            .is_some_and(|(v, _, _)| v.position == scene.position);
        if changed {
            std::mem::swap(&mut self.previous, &mut self.batches);
            self.stream.collect(&scene, eye, detail, &mut self.batches);
            // Reject whole grass instances before the vertex shader. Keep the
            // canonical stream intact for collision and replay. Distant tufts
            // thin over a staggered band at the end of their existing fade.
            for i in [2, 10] {
                self.batches[i].retain(|&[x, z, angle, b, h, _, grade, _]| {
                    let tall = angle < 0.;
                    if grade > 0.63
                        || !(0.23..=840.).contains(&h)
                        || (h < 6. && b > 0.23 + 0.11 * h)
                    {
                        return false;
                    }
                    let d2 = x * x + z * z;
                    if tall && (h < 3. || d2 < 25.) {
                        return false;
                    }
                    let range = detail.ranges[if tall { 3 } else { 2 }];
                    let end = if detail.foliage < 3 {
                        0.86 + 0.14 * (b * 13.71).fract()
                    } else {
                        1.
                    };
                    d2 <= (range * end).powi(2)
                });
            }
            self.uploaded = Some(key);
        }
        glUseProgram(self.shader);
        air.bind(self.air);
        set_origin(self.origin);
        glUniform4f(self.view, x, y, eye, 0.);
        let [trees, rocks, grass, tufts] = detail.ranges;
        glUniform4f(self.ranges, trees, rocks, grass, tufts);
        glUniform4f(self.angles, s, c, sn, cs);
        glUniform3f(self.sun, sun[0], sun[1], sun[2]);
        glUniform1f(self.time, time);
        glBindBuffer(ARRAY, self.buffers[0]);
        glVertexAttribPointer(0, 3, 0x1406, 0, 28, std::ptr::null_mut());
        glVertexAttribPointer(1, 4, 0x1406, 0, 28, 12 as Ptr);
        glVertexAttribDivisor(3, 1);
        glVertexAttribDivisor(2, 1);
        for i in 0..4 {
            glEnableVertexAttribArray(i);
        }
        glEnable(BLEND);
        glBlendFunc(0x302, 0x303);
        for species in [
            8, 9, 11, 12, 13, 14, 19, 20, 21, 22, 0, 1, 3, 4, 5, 6, 15, 16, 17, 18, 7, 10, 2,
        ] {
            if species == 7 {
                glDisable(BLEND);
            }
            let roots = &self.batches[species];
            if roots.is_empty() {
                continue;
            }
            let first = self.offsets[species];
            let mut count = self.offsets[species + 1] - first;
            if species == 2 && detail.foliage == 1 {
                count /= 2;
            }
            glBindBuffer(ARRAY, self.buffers[species + 1]);
            glVertexAttribPointer(2, 4, 0x1406, 0, 32, std::ptr::null_mut());
            glVertexAttribPointer(3, 4, 0x1406, 0, 32, 16 as Ptr);
            if changed && (!compare || *roots != self.previous[species]) {
                glBufferData(
                    ARRAY,
                    (roots.len() * size_of::<Root>()) as isize,
                    roots.as_ptr() as Ptr,
                    0x88e0,
                );
            }
            glDrawArraysInstanced(4, first, count, roots.len() as i32);
        }
        for i in 0..4 {
            glDisableVertexAttribArray(i);
        }
        glVertexAttribDivisor(2, 0);
        glVertexAttribDivisor(3, 0);
        glBindBuffer(ARRAY, 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn close_models_add_real_faces() {
        let (vertices, offsets) = meshes();
        for kind in 0..7 {
            let faces = |i: usize| (offsets[i + 1] - offsets[i]) / 3;
            let (base, close) = (faces(kind), faces(kind + 8));
            println!("species {kind}: {base} -> {close} triangles");
            assert!(close > base);
            for tri in
                vertices[offsets[kind + 8] as usize..offsets[kind + 9] as usize].chunks_exact(3)
            {
                assert!(
                    tri[0][3..6].iter().any(|v| v.abs() > 1e-9),
                    "zero-area face on model {kind}"
                );
            }
        }
    }
    #[test]
    fn bounded_batches_and_stable_roots() {
        let (vertices, offsets) = meshes();
        assert_eq!(vertices.len(), offsets[BATCHES] as usize);
        assert!(vertices.iter().flatten().all(|x| x.is_finite()));
        let mut scene = View {
            position: [0., 0.],
            east_scale: 1.,
            direction: [0., 1.],
            half_width: 1.3,
        };
        let mut batches = Default::default();
        let mut stream = stream::Stream::default();
        stream.collect(&scene, 2., test_detail(3), &mut batches);
        let original = batches.clone();
        let mut total = 0;
        for (species, roots) in original.iter().enumerate() {
            let count = offsets[species + 1] - offsets[species];
            assert_eq!(count % 3, 0);
            total += count as usize * roots.len();
        }
        assert!(original[2].len() > 600 && !original[3].is_empty());
        assert!(total < 60000, "{total} scatter vertices");
        scene.direction = [0.6, 0.8];
        stream.collect(&scene, 2., test_detail(3), &mut batches);
        assert!(original[2].iter().any(|p| batches[2].contains(p)));
        scene.direction = [0., 1.];
        for i in 1..12 {
            scene.position = [i as f32 * 15243., -21000.];
            stream.collect(&scene, 2., test_detail(3), &mut batches);
            assert!(stream.len() < 400);
        }
        scene.position = [0., 0.];
        stream.collect(&scene, 2., test_detail(3), &mut batches);
        assert_eq!(batches, original);
    }

    #[test]
    fn woodland_meshes_have_two_non_degenerate_lods() {
        let (v, off) = meshes();
        for k in WOODS..WOODS + 4 {
            assert!(off[k + 5] - off[k + 4] > off[k + 1] - off[k]);
            for i in [k, k + 4] {
                for tri in v[off[i] as usize..off[i + 1] as usize].chunks_exact(3) {
                    assert!(tri[0][3..6].iter().any(|n| n.abs() > 1e-8));
                }
            }
        }
    }
}
