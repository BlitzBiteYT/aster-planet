// The three hanging springs above Palm Strand. Each loft has its own root
// in east/up/north metres and shares one immutable, non-instanced buffer.
use super::*;
use crate::world::drainage::PLUNGE;
#[path = "springs.rs"]
mod springs;
type Packed = [f32; 10];

#[derive(PartialEq, Clone, Copy)]
pub(in crate::render::surface) enum Pass {
    Solid,
    Mirror,
    Spray,
}

struct Island {
    center: Point,
    radius: f32,
    depth: f32,
    tip: f32,
    sides: usize,
}
const ISLANDS: [Island; 3] = [
    Island {
        center: [-382., 531., 1050.],
        radius: 101.,
        depth: 1.24,
        tip: 0.19,
        sides: 7,
    },
    Island {
        center: [234., 365., 732.],
        radius: 117.,
        depth: 0.98,
        tip: -0.21,
        sides: 9,
    },
    Island {
        center: [1012., 472., 1230.],
        radius: 122.,
        depth: 1.08,
        tip: 0.31,
        sides: 8,
    },
];

const RANGE: f32 = 6600.;

fn visible(cam: &Camera, eye: f32, [s, c, sn, cs]: [f32; 4]) -> bool {
    // Beyond the local projection the cluster is already below pixel size.
    if eye >= 7300. || cam.pitch.abs() > 0.085 || cam.yaw.abs() > 0.085 {
        return false;
    }
    let scale = cam.pitch.cos();
    ISLANDS.iter().any(|island| {
        let [east, up, north] = island.center;
        let x = (east - cam.yaw * 100000.) * scale;
        let z = north - cam.pitch * 100000.;
        let min_dy = (eye - up).max(0.);
        if x * x + z * z + min_dy * min_dy > RANGE * RANGE {
            return false;
        }
        // Looking up, terrain under the camera and planetary curvature can
        // only reduce depth. Enclose every vertex in a two-radius sphere.
        s > 0. || (x * sn + z * cs) * c - (up - eye) * s + 2. * island.radius > 0.
    })
}

fn mesh(island: &Island) -> Vec<Vertex> {
    let mut vertices = Vec::new();
    let mut ring = Vec::new();
    // Offset the keel, break up the rim and fold a bright turf lip over it.
    for i in 0..island.sides {
        let a = TAU * i as f32 / island.sides as f32;
        let (s, c) = a.sin_cos();
        let x = c * (1. + 0.12 * (3. * a).cos());
        let z = s * (0.74 + 0.13 * (2. * a).sin());
        let y = 0.11 * (4. * a + island.tip).sin();
        ring.push([
            [island.tip, -island.depth, 0.],
            [0.53 * x + island.tip, -0.58 + y * 2.1, 0.62 * z],
            [x, y - 0.09, z],
            [0.84 * x, 0.21 + y, 0.83 * z],
            [-island.tip, 0.35, 0.],
        ]);
    }
    for i in 0..ring.len() {
        let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
        for j in 0..4 {
            let material = if j < 2 { 0. } else { 1. };
            if j > 0 {
                triangle(&mut vertices, a[j], a[j + 1], b[j], material);
            }
            if j < 3 {
                triangle(&mut vertices, b[j], a[j + 1], b[j + 1], material);
            }
        }
    }
    // Exposed crystal seams project from the underside at different angles.
    for (x, z, length) in [(-0.42, -0.36, 0.77), (0.31, -0.34, 0.86), (0.51, 0.1, 0.55)] {
        let tip = x + island.tip * 0.45;
        solid(
            &mut vertices,
            5,
            4.,
            &[
                [tip, -length, z, 0.],
                [x, -0.34, z, 0.114],
                [x, 0., z, 0.076],
            ],
        );
    }
    // A small grove gives a sense of scale against the bare facets.
    for (x, z, h) in [
        (-0.38, -0.12, 0.55),
        (-0.17, -0.13, 0.46),
        (0.42, -0.1, 0.43),
    ] {
        solid(
            &mut vertices,
            4,
            2.,
            &[[x, 0.12, z, 0.019], [x, h, z, 0.011]],
        );
        solid(
            &mut vertices,
            5,
            3.,
            &[
                [x, h - 0.1, z, 0.],
                [x, h - 0.04, z, 0.117],
                [x + 0.025, h + 0.047, z, 0.085],
                [x, h + 0.1, z, 0.],
            ],
        );
    }
    vertices
}

#[derive(Default)]
pub(in crate::render::surface) struct Islands {
    buffer: u32,
    count: i32,
    splash_count: i32,
    wind: i32,
    mirror: i32,
    shader: u32,
    view: i32,
    angles: i32,
    origin: [i32; 2],
    sun: i32,
    air: [i32; 5],
}

impl Islands {
    pub(super) unsafe fn init(&mut self) -> bool {
        let id = program(
            grounded!("palette.glsl", "islands.vert"),
            include_str!("islands.frag"),
        );
        if id == 0 {
            return false;
        }
        self.shader = id;
        self.air = Air::slots(id);
        let loc = |s: &std::ffi::CStr| glGetUniformLocation(id, s.as_ptr().cast());
        self.view = loc(c"view");
        self.wind = loc(c"wind");
        self.mirror = loc(c"mirrorSign");
        self.angles = loc(c"angles");
        self.origin = [loc(c"origin"), loc(c"eyeGround")];
        self.sun = loc(c"sun");
        glUniform1i(loc(c"isles"), 5);
        glUniform1i(loc(c"terrain"), 1);
        glUniform1i(loc(c"ridges"), 2);
        let mut data = Vec::new();
        for island in &ISLANDS {
            for [x, y, z, nx, ny, nz, kind] in mesh(island) {
                let [east, up, north] = island.center;
                let r = island.radius;
                data.push([x * r, y * r, z * r, nx, ny, nz, kind, east, up, north]);
            }
        }
        for (i, island) in ISLANDS.iter().enumerate() {
            springs::waterfall(&mut data, island, PLUNGE[i], i == 1);
        }
        self.count = data.len() as i32;
        for (i, impact) in PLUNGE.into_iter().enumerate() {
            springs::splash(&mut data, impact, if i == 1 { 1.11 } else { 0.93 });
        }
        self.splash_count = data.len() as i32 - self.count;
        glGenBuffers(1, &mut self.buffer);
        glBindBuffer(ARRAY, self.buffer);
        glBufferData(
            ARRAY,
            std::mem::size_of_val(data.as_slice()) as isize,
            data.as_ptr() as Ptr,
            0x88e4,
        );
        true
    }

    pub(in crate::render::surface) unsafe fn draw(
        &self,
        cam: &Camera,
        view: [f32; 4],
        angles: [f32; 4],
        sun: Point,
        air: Air,
        time: f32,
        pass: Pass,
        set_origin: impl Fn([i32; 2]),
    ) {
        if !visible(cam, view[2], angles) {
            return;
        }
        glUseProgram(self.shader);
        glUniform1f(self.wind, time);
        glUniform1f(self.mirror, if pass == Pass::Mirror { -1. } else { 1. });
        air.bind(self.air);
        set_origin(self.origin);
        glUniform4f(self.view, view[0], view[1], view[2], RANGE);
        glUniform4f(self.angles, angles[0], angles[1], angles[2], angles[3]);
        glUniform3f(self.sun, sun[0], sun[1], sun[2]);
        glBindBuffer(ARRAY, self.buffer);
        glVertexAttribPointer(0, 3, 0x1406, 0, 40, std::ptr::null_mut());
        glVertexAttribPointer(1, 4, 0x1406, 0, 40, 12 as Ptr);
        glVertexAttribPointer(2, 3, 0x1406, 0, 40, 28 as Ptr);
        for i in 0..3 {
            glEnableVertexAttribArray(i);
        }
        if pass == Pass::Spray {
            glDrawArrays(4, self.count, self.splash_count);
        } else {
            glDrawArrays(4, 0, self.count);
        }
        for i in 0..3 {
            glDisableVertexAttribArray(i);
        }
        glBindBuffer(ARRAY, 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hanging_islands_have_closed_hulls_and_clear_the_lagoon() {
        for island in &ISLANDS {
            let mesh = mesh(island);
            let mut edges = Vec::new();
            for tri in mesh.chunks_exact(3) {
                for v in tri {
                    assert!(v.iter().all(|x| x.is_finite()));
                    assert!(v[3..6].iter().any(|&x| x != 0.));
                    assert!(v[0] * v[0] + v[1] * v[1] + v[2] * v[2] < 4.);
                    let [x, y, z] = island.center;
                    let r = island.radius;
                    let ground = crate::island(x + r * v[0], z + r * v[2], 734);
                    assert!(y + r * v[1] > ground.max(0.) + 100.);
                }
                if tri[0][6] <= 1. {
                    for i in 0..3 {
                        edges.push((&tri[i][..3], &tri[(i + 1) % 3][..3]));
                    }
                }
            }
            assert!(!edges.is_empty());
            for &(a, b) in &edges {
                assert_eq!(edges.iter().filter(|&&pair| pair == (b, a)).count(), 1);
            }
        }
    }

    #[test]
    fn draw_hanging_islands_only_near_the_bay() {
        let mut cam = Camera {
            zoom: 512.,
            ..Default::default()
        };
        let (eye, tilt) = cam.descent();
        let (s, c) = tilt.sin_cos();
        assert!(visible(&cam, eye, [s, c, 0., 1.]));
        assert!(!visible(&cam, eye, [s, c, 0., -1.]));
        assert!(!visible(&cam, 18344., [1., 0., 0., 1.]));
        cam.yaw = 0.12;
        assert!(!visible(&cam, eye, [s, c, -1., 0.]));
    }
}
