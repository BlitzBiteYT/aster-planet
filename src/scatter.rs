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
type Root = [f32; 4];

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

fn meshes() -> (Vec<Vertex>, [i32; 4]) {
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
    let end = v.len() as i32;
    (v, [0, rock, grass, end])
}

fn hash(x: i32, y: i32, seed: u32) -> u32 {
    let mut h = (x as u32).wrapping_mul(1597334677) ^ (y as u32).wrapping_mul(3812015801) ^ seed;
    h = (h ^ (h >> 16)).wrapping_mul(2246822519);
    h ^ (h >> 13)
}

struct View {
    position: [f32; 2],
    east_scale: f32,
    direction: [f32; 2],
    half_width: f32,
}

impl View {
    fn collect(&self, roots: &mut Vec<Root>, species: usize) {
        roots.clear();
        self.collect_layer(roots, species);
        // Sparse tall grass beyond the near carpet shares its instance stream.
        if species == 2 {
            self.collect_layer(roots, 3);
        }
    }

    fn collect_layer(&self, roots: &mut Vec<Root>, layer: usize) {
        let (step, radius, margin, density) = [
            (12., 132., 6., 0.56),
            (4.8, 48., 2.5, 0.32),
            (0.4, 13., 0.55, 0.86),
            (1.65, 34., 1., 0.72),
        ][layer];
        let [sn, cs] = self.direction;
        let [x, y] = self.position;
        let cx = x / step;
        let cy = y / step;
        let rows = (radius / step).ceil() as i32;
        let cols = (radius / (step * self.east_scale)).ceil() as i32;
        for j in cy.floor() as i32 - rows..=cy.floor() as i32 + rows {
            for i in cx.floor() as i32 - cols..=cx.floor() as i32 + cols {
                let h = hash(i, j, [3523, 8653, 16572, 24853][layer]);
                let byte = |n: u32| ((h >> n) & 255) as f32 / 256.;
                if byte(24) > density {
                    continue;
                }
                let dx = (i as f32 - cx + 0.12 + byte(0) * 0.76) * step * self.east_scale;
                let dz = (j as f32 - cy + 0.12 + byte(8) * 0.76) * step;
                let depth = dx * sn + dz * cs;
                if dx * dx + dz * dz > radius * radius
                    || depth < -margin
                    || (dx * cs - dz * sn).abs()
                        > self.half_width * depth.max(0.) + margin * (1. + self.half_width)
                {
                    continue;
                }
                // Thin the outer meadow in irregular clumps, leaving some taller tufts.
                let variation = byte(24) / density;
                if layer == 2
                    && variation < 0.45
                    && hash(i.div_euclid(5), j.div_euclid(5), 79) % 3 == 0
                {
                    continue;
                }
                let rotation = if layer == 3 { -1. - byte(16) } else { byte(16) };
                roots.push([dx, dz, rotation, variation]);
            }
        }
    }
}
#[derive(Default)]
pub(super) struct Scatter {
    shader: u32,
    buffers: [u32; 2],
    offsets: [i32; 4],
    roots: Vec<Root>,
    view: i32,
    origin: i32,
    angles: i32,
    sun: i32,
    time: i32,
}
impl Scatter {
    pub unsafe fn init(&mut self) -> bool {
        let id = program(
            concat!(
                include_str!("heights.glsl"),
                include_str!("palette.glsl"),
                include_str!("scatter.vert")
            ),
            include_str!("scatter.frag"),
        );
        if id == 0 {
            return false;
        }
        self.shader = id;
        glUseProgram(id);
        let loc = |s: &std::ffi::CStr| glGetUniformLocation(id, s.as_ptr().cast());
        self.view = loc(c"view");
        self.angles = loc(c"angles");
        self.sun = loc(c"sun");
        self.time = loc(c"wind");
        self.origin = loc(c"origin");
        glUniform1i(loc(c"isles"), 5);
        glUniform1i(loc(c"terrain"), 1);
        glUniform1i(loc(c"ridges"), 2);
        let (vertices, offsets) = meshes();
        self.offsets = offsets;
        glGenBuffers(2, self.buffers.as_mut_ptr());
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
        angles: [f32; 4],
        sun: [f32; 3],
        time: f32,
        set_origin: impl Fn(i32),
    ) {
        let [x, y, eye, quality] = view;
        let [s, c, sn, cs] = angles;
        if eye >= 100. || cam.pitch.abs() > 1.1 {
            return;
        }
        let scene = View {
            position: [cam.yaw * 100000., cam.pitch * 100000.],
            east_scale: cam.pitch.cos(),
            direction: [sn, cs],
            half_width: x / (c - s.abs() * y).max(0.5),
        };
        glUseProgram(self.shader);
        set_origin(self.origin);
        glUniform4f(self.view, x, y, eye, quality);
        glUniform4f(self.angles, s, c, sn, cs);
        glUniform3f(self.sun, sun[0], sun[1], sun[2]);
        glUniform1f(self.time, time);
        glBindBuffer(ARRAY, self.buffers[0]);
        glVertexAttribPointer(0, 3, 0x1406, 0, 28, std::ptr::null_mut());
        glVertexAttribPointer(1, 4, 0x1406, 0, 28, 12 as Ptr);
        glBindBuffer(ARRAY, self.buffers[1]);
        glVertexAttribPointer(2, 4, 0x1406, 0, 16, std::ptr::null_mut());
        glVertexAttribDivisor(2, 1);
        for i in 0..3 {
            glEnableVertexAttribArray(i);
        }
        glEnable(BLEND);
        glBlendFunc(0x302, 0x303);
        for (species, limit) in [100., 36., 12.].into_iter().enumerate() {
            if species == 2 {
                glDisable(BLEND);
            }
            if eye >= limit {
                continue;
            }
            scene.collect(&mut self.roots, species);
            if self.roots.is_empty() {
                continue;
            }
            let first = self.offsets[species];
            let mut count = self.offsets[species + 1] - first;
            if species == 2 && quality <= 75. {
                count /= 2;
            }
            glBufferData(
                ARRAY,
                (self.roots.len() * size_of::<Root>()) as isize,
                self.roots.as_ptr() as Ptr,
                0x88e0,
            );
            glDrawArraysInstanced(4, first, count, self.roots.len() as i32);
        }
        for i in 0..3 {
            glDisableVertexAttribArray(i);
        }
        glVertexAttribDivisor(2, 0);
        glBindBuffer(ARRAY, 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_batches_and_stable_roots() {
        let (vertices, offsets) = meshes();
        assert_eq!(vertices.len(), offsets[3] as usize);
        assert!(vertices.iter().flatten().all(|x| x.is_finite()));
        let mut scene = View {
            position: [0., 0.],
            east_scale: 1.,
            direction: [0., 1.],
            half_width: 1.3,
        };
        let mut roots = Vec::new();
        let mut total = 0;
        for species in 0..3 {
            scene.collect(&mut roots, species);
            let count = offsets[species + 1] - offsets[species];
            assert_eq!(count % 3, 0);
            total += count as usize * roots.len();
            if species == 2 {
                assert!(roots.len() > 600);
            }
            let fixed = *roots
                .iter()
                .find(|p| p[1] > 3. && p[0].abs() < p[1] * 0.3)
                .unwrap();
            scene.direction = [0.6, 0.8];
            scene.collect(&mut roots, species);
            assert!(roots.contains(&fixed));
            scene.direction = [0., 1.];
        }
        assert!(total < 60000, "{total} scatter vertices");
    }
}
