// Small resident groups around the seven tour stops. A group's seed and
// timetable depend only on its home cell, never the cell of an observer.
use super::*;
#[path = "landmarks.rs"]
mod landmarks;
#[path = "village.rs"]
mod village;
type Pos = [f32; 2];
pub(super) fn ground([x, z]: Pos) -> f32 {
    stream::terrain(x, z).0.max(0.)
}
fn offset([x, z]: Pos, a: f32, b: f32) -> Pos {
    [x + a, z + b]
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Region {
    Strand,
    Caldera,
    Pine,
    Savanna,
    Mesa,
    Ice,
    Ember,
}
use Region::*;

#[derive(Clone, Copy)]
struct Group {
    region: Region,
    home: Pos,
}
const GROUPS: [Group; 9] = [
    Group {
        region: Strand,
        home: [-11., 39.],
    },
    Group {
        region: Strand,
        home: [129., 220.],
    },
    Group {
        region: Caldera,
        home: [-3840., -3570.],
    },
    Group {
        region: Pine,
        home: [-5395., 2865.],
    },
    Group {
        region: Savanna,
        home: [3418., -4973.],
    },
    Group {
        region: Savanna,
        home: [3502., -5018.],
    },
    Group {
        region: Mesa,
        home: [715., -4370.],
    },
    Group {
        region: Ice,
        home: [5652., 3230.],
    },
    Group {
        region: Ember,
        home: [4884., -1254.],
    },
];
impl Group {
    fn owner(self) -> (i32, i32) {
        let [x, z] = self.home.map(|v| (v / 96.).floor() as i32);
        (x, z)
    }
    fn seed(self) -> u32 {
        let (x, z) = self.owner();
        hash(x, z, planet::read(|p| p.plants))
    }
    fn encounter(self, t: f32) -> f32 {
        let u = (t + (self.seed() % 45) as f32) % 50.;
        // A brief visitor glides in every 50 seconds. Taper both ends.
        ((u - 40.) * 0.7).clamp(0., 1.) * ((50. - u) * 0.7).clamp(0., 1.)
    }
}

fn wing(
    v: &mut Vec<Vertex>,
    [x, y, z]: Point,
    r: f32,
    heading: f32,
    beat: f32,
    mat: f32,
    detail: bool,
) {
    let (s, c) = heading.sin_cos();
    let at = |u: f32, b: f32, w: f32| [x + r * (c * u + s * w), y + r * b, z + r * (c * w - s * u)];
    let nose = at(0., 0., 0.45);
    let tail = at(0., 0., -0.54);
    for sign in [-1., 1.] {
        let tip = at(sign, beat, -0.31);
        let joint = at(sign * 0.46, beat * 0.36 + 0.13, 0.09);
        triangle(v, nose, tip, joint, mat);
        triangle(v, joint, tip, tail, mat);
        if detail {
            let spine = at(0., 0.12, -0.12);
            triangle(v, nose, joint, spine, mat);
            triangle(v, joint, tail, spine, if mat == 4. { 5. } else { mat });
            triangle(v, nose, at(sign * 0.14, -0.08, -0.25), tail, 11.);
        } else {
            triangle(v, nose, joint, tail, mat);
        }
    }
    if detail {
        triangle(v, tail, at(0.058, 0., -0.41), at(-0.12, 0.07, -1.48), mat);
    }
}

fn grazer(v: &mut Vec<Vertex>, home: Pos, t: f32, phase: f32, detail: bool) {
    let u = t * TAU / 25. + phase;
    // Slow down at the ends of the loop to feed. Follow the tangent instead
    // of flipping direction when the herd doubles back.
    let a = u + 0.39 * (2. * u).sin();
    let [x, z] = offset(home, 3.5 * a.sin(), 1.6 * (a * 2.).sin());
    let h = ground([x, z]);
    let (s, c) = (3.2 * (2. * a).cos()).atan2(3.5 * a.cos()).sin_cos();
    let graze = (u.sin().abs() * 2.6 - 1.53).clamp(0., 1.);
    let to_world = |dx: f32, dz: f32| [x + dx * c - dz * s, z + dx * s + dz * c];
    let first = v.len();
    for side in [-1., 1.] {
        for end in [-1., 1.] {
            let hip = end * 0.57;
            let b = side * 0.24;
            let stride = (u * 17. + phase).sin() * side * end * (1. - graze);
            let toe = hip + stride * 0.33;
            let y = ground(to_world(toe, b)) - 0.1;
            let leg = [
                [toe, y, b, 0.073],
                [hip - end * 0.09 + stride * 0.11, h + 0.76, b, 0.086],
                [hip, h + 1.61, b, 0.14],
            ];
            if detail {
                solid(v, 4, 12., &leg);
            } else {
                solid(v, 3, 12., &[leg[0], leg[2]]);
            }
        }
    }
    let torso = v.len();
    solid(
        v,
        if detail { 8 } else { 4 },
        2.,
        &[
            [0., h + 1.15, 0., 0.],
            [0., h + 1.49, 0., 0.88],
            [0., h + 1.84, 0., 0.92],
            [0., h + 2.11, 0., 0.],
        ],
    );
    for vertex in &mut v[torso..] {
        vertex[2] *= 0.55;
        vertex[5] /= 0.55;
    }
    let hx = 1.02 + graze * 0.86;
    let head = h + 2.82 - 2.34 * graze;
    solid(
        v,
        5,
        3.,
        &[[0.56, h + 1.6, 0., 0.32], [hx, head, 0., 0.173]],
    );
    solid(
        v,
        5,
        2.,
        &[
            [hx + 0.36, head - 0.24, 0., 0.1],
            [hx + 0.13, head, 0., 0.32],
            [hx, head + 0.19, 0., 0.14],
            [hx, head + 0.21, 0., 0.],
        ],
    );
    if detail {
        for side in [-1., 1.] {
            solid(
                v,
                4,
                12.,
                &[
                    [hx, head + 0.09, side * 0.1, 0.083],
                    [hx - 0.31, head + 0.63, side * 0.24, 0.],
                ],
            );
            triangle(
                v,
                [hx, head + 0.1, side * 0.13],
                [hx - 0.11, head + 0.24, side * 0.46],
                [hx - 0.13, head, side * 0.16],
                3.,
            );
        }
        solid(
            v,
            4,
            12.,
            &[
                [-1.13, h + 1.06, (u * 9.).sin() * 0.18, 0.043],
                [-0.75, h + 1.78, 0., 0.07],
            ],
        );
    }
    for vertex in &mut v[first..] {
        [vertex[0], vertex[2]] = to_world(vertex[0], vertex[2]);
        let (nx, nz) = (vertex[3], vertex[5]);
        vertex[3] = c * nx - s * nz;
        vertex[5] = s * nx + c * nz;
    }
}

fn populate(v: &mut Vec<Vertex>, group: Group, t: f32, far: bool) {
    let seed = group.seed();
    let phase = (seed % 1000) as f32 * 0.00628;
    let home = group.home;
    let region = group.region;
    let h = ground(home);
    let count = if far {
        3
    } else {
        match region {
            Pine | Ember => 26,
            Savanna => 5,
            Strand => 4,
            _ => 8,
        }
    };
    for i in 0..count {
        let k = i as f32;
        let a = phase + k * 2.4;
        let u = t * TAU / 25. + a;
        match region {
            Savanna => grazer(v, offset(home, (k - 2.) * 3.9, 5. * a.cos()), t, a, !far),
            Pine | Ember | Ice => {
                let lava = region == Ember;
                let scale = if region == Pine { 1. } else { 6. };
                let y = if lava {
                    (k * 0.38 + t * 0.12).fract() * 5.
                } else {
                    1.96 + 1.17 * (u * 5.).cos()
                };
                let [x, z] = offset(
                    home,
                    scale * (a.cos() * 6. + u.cos()),
                    scale * (a.sin() * 5. + u.sin()),
                );
                let y = ground([x, z]) + scale * y;
                let r = scale * (0.075 + 0.031 * (u * 7.).sin());
                if region == Pine {
                    wing(
                        v,
                        [x, y, z],
                        r * 1.58,
                        u,
                        0.92 * (u * 26.).cos(),
                        10.,
                        false,
                    );
                }
                solid(
                    v,
                    4,
                    match region {
                        Ice => 7.,
                        Ember => 9.,
                        _ => 10.,
                    },
                    &[
                        [x, y - r * 1.84, z, 0.],
                        [x, y, z, r],
                        [x, y + r * 1.84, z, 0.],
                    ],
                );
            }
            _ => {
                let bay = region == Strand;
                let size = if bay { 1.67 } else { 3.8 };
                let span = if bay { 14. } else { 66. };
                let [x, z] = offset(home, span * u.sin(), span * 0.57 * u.cos());
                let y = if bay {
                    1.32 + 0.94 * (3. * u).cos()
                } else {
                    h.max(ground([x, z])) + 57. + 19. * (2. * u).sin()
                };
                wing(
                    v,
                    [x, y, z],
                    size,
                    u + TAU * 0.25,
                    0.33 * (u * if bay { 6. } else { 12. }).cos(),
                    if bay { 4. } else { 11. },
                    !far,
                );
            }
        }
    }
    let visitor = group.encounter(t);
    if visitor > 0. {
        let (r, material) = match region {
            Strand => (5., 5.),
            Caldera => (19., 10.),
            Pine => (0.85, 5.),
            Savanna => (3., 11.),
            Mesa => (9., 9.),
            Ice => (9., 5.),
            Ember => (13., 9.),
        };
        let u = t * TAU / 10. + phase;
        let [x, z] = offset(home, 3. * r * u.cos(), 1.8 * r * u.sin());
        wing(
            v,
            [x, h.max(ground([x, z])) + r * (2.55 + 0.52 * u.cos()), z],
            r * visitor
                * if planet::read(|p| p.version >= planet::CUSTOM) {
                    0.29
                } else {
                    1.
                },
            -u,
            0.49 * (u * 3.).cos(),
            material,
            true,
        );
    }
}

#[derive(Default)]
pub(super) struct Life {
    data: Vec<Vertex>,
    shader: u32,
    buffer: u32,
    air: [i32; 5],
    view: i32,
    angles: i32,
    sun: i32,
    origin: [i32; 2],
}

impl Life {
    pub(super) unsafe fn init(&mut self) -> bool {
        let id = program(
            grounded!("palette.glsl", "life.vert"),
            include_str!("scatter.frag"),
        );
        if id == 0 {
            return false;
        }
        self.shader = id;
        self.air = Air::slots(id);
        let loc = |s: &std::ffi::CStr| glGetUniformLocation(id, s.as_ptr().cast());
        self.view = loc(c"view");
        self.angles = loc(c"angles");
        self.sun = loc(c"sun");
        self.origin = [loc(c"origin"), loc(c"eyeGround")];
        glUniform1i(loc(c"isles"), 5);
        glUniform1i(loc(c"terrain"), 1);
        glUniform1i(loc(c"ridges"), 2);
        glGenBuffers(1, &mut self.buffer);
        true
    }
    fn geometry(&mut self, pos: Pos, eye: f32, t: f32, detail: Detail) {
        self.data.clear();
        let distance = |[x, z]: Pos| (x - pos[0]).hypot(z - pos[1]).hypot(eye);
        // Small luminous caps anchor the understorey at night. Cells are
        // independent of view heading and shrink before leaving the near set.
        if eye < 12.
            && detail.foliage > 1
            && planet::read(|p| p.version >= 2 && matches!(p.biome(), 0 | 1 | 6 | 7))
        {
            let seed = planet::read(|p| p.plants);
            for ix in -2..=2 {
                for iz in -2..=2 {
                    let x = (pos[0] / 7.).round() as i32 + ix;
                    let z = (pos[1] / 7.).round() as i32 + iz;
                    let h = super::hash(x, z, seed ^ 999);
                    if h % 3 != 0 {
                        continue;
                    }
                    let center = [
                        x as f32 * 7. + (h % 61) as f32 * 0.08,
                        z as f32 * 7. + ((h >> 8) % 61) as f32 * 0.08,
                    ];
                    let size = ((14. - distance(center)) / 5.).clamp(0., 1.);
                    if size <= 0. {
                        continue;
                    }
                    for i in 0..3 {
                        let [a, b] =
                            offset(center, i as f32 * 0.19, if i == 1 { 0.28 } else { 0. });
                        let (y, slope) = stream::terrain(a, b);
                        if y < 4. || slope > 0.25 {
                            continue;
                        }
                        let r = size * (0.155 - i as f32 * 0.027);
                        solid(
                            &mut self.data,
                            4,
                            11.,
                            &[[a, y - r, b, r * 0.24], [a, y + 1.62 * r, b, r * 0.19]],
                        );
                        solid(
                            &mut self.data,
                            6,
                            5.,
                            &[
                                [a, y + 1.32 * r, b, 0.],
                                [a, y + 1.54 * r, b, r],
                                [a, y + 2.1 * r, b, r * 0.42],
                                [a, y + 2.2 * r, b, 0.],
                            ],
                        );
                    }
                }
            }
        }
        // Flocks orbit deterministic home cells. Keep positions in world
        // space and clear the terrain under each bird, even over ridges.
        if eye < 250. && detail.foliage > 1 {
            let seed = planet::read(|p| p.plants);
            for ix in -1..=1 {
                for iz in -1..=1 {
                    let x = (pos[0] / 150.).round() as i32 + ix;
                    let z = (pos[1] / 150.).round() as i32 + iz;
                    let h = super::hash(x, z, seed);
                    if h % 3 != 0 {
                        continue;
                    }
                    let center = [x as f32 * 150., z as f32 * 150.];
                    let d = distance(center);
                    if d > 216. {
                        continue;
                    }
                    for k in 0..4 {
                        let a =
                            t * std::f32::consts::TAU * 0.026 + (h % 200) as f32 + k as f32 * 0.084;
                        let (s, c) = a.sin_cos();
                        let r = 42. + k as f32 * 2.;
                        let at = offset(center, s * r, c * r);
                        let y = ground(at) + 23. + 3. * (a * 2.).sin() + k as f32;
                        wing(
                            &mut self.data,
                            [at[0], y, at[1]],
                            0.82 * ((216. - d) / 42.).min(1.),
                            a + 1.5708,
                            0.33 * (t * 8.79646 + a).sin(),
                            0.,
                            false,
                        );
                    }
                }
            }
        }
        if !planet::home() {
            // Native fauna follow the local climate instead of the starter tour.
            let region = match planet::read(|p| p.biome()) {
                0 if planet::read(|p| p.version == 1) => Strand,
                0 | 6 | 7 => Pine,
                1 => Pine,
                2 => Savanna,
                3 => Mesa,
                4 => Ice,
                _ => Ember,
            };
            let home = if let Some(seed) = planet::read(|p| (p.version >= 2).then_some(p.plants)) {
                let mut point = [10., 24.];
                for n in 0..6 {
                    let h = super::hash(n, 0, seed ^ 0x7c41);
                    let candidate = [
                        (h as u8 as f32 - 128.) * 0.42,
                        23. + ((h >> 8) as u8 as f32) * 0.23,
                    ];
                    if ground(candidate) > 6. {
                        point = candidate;
                        break;
                    }
                }
                point
            } else {
                match region {
                    Strand => [0., 225.],
                    Mesa | Ice => [20., 100.],
                    _ => [10., 24.],
                }
            };
            let d = distance(home);
            if d < detail.ranges[0] {
                populate(
                    &mut self.data,
                    Group { region, home },
                    t,
                    d > 110. || detail.foliage == 1,
                );
            }
            return;
        }
        // Resolve by home, never by the cell the moving model is inside.
        for group in GROUPS {
            let d = distance(group.home);
            if d < detail.ranges[0] {
                populate(&mut self.data, group, t, d > 110. || detail.foliage == 1);
            }
        }
        landmarks::build(&mut self.data, t, distance);
    }
    pub(super) unsafe fn draw(
        &mut self,
        view: [f32; 4],
        angles: [f32; 4],
        sun: Point,
        air: Air,
        time: f32,
        detail: Detail,
        set_origin: impl Fn([i32; 2]),
    ) {
        if view[2] > 1300. || air.field[0].abs() > 8000. || air.field[1].abs() > 8000. {
            return;
        }
        self.geometry([air.field[0], air.field[1]], view[2], time * 500., detail);
        village::draw(
            &mut self.data,
            [air.field[0], air.field[1]],
            view[2],
            detail.foliage,
            air.values[0] + air.values[1],
        );
        if self.data.is_empty() {
            return;
        }
        glUseProgram(self.shader);
        air.bind(self.air);
        set_origin(self.origin);
        glUniform4f(self.view, view[0], view[1], view[2], view[3]);
        glUniform4f(self.angles, angles[0], angles[1], angles[2], angles[3]);
        glUniform3f(self.sun, sun[0], sun[1], sun[2]);
        glBindBuffer(ARRAY, self.buffer);
        glBufferData(
            ARRAY,
            std::mem::size_of_val(self.data.as_slice()) as isize,
            self.data.as_ptr() as Ptr,
            0x88e0,
        );
        glVertexAttribPointer(0, 3, 0x1406, 0, 28, std::ptr::null_mut());
        glVertexAttribPointer(1, 4, 0x1406, 0, 28, 12 as Ptr);
        glEnableVertexAttribArray(0);
        glEnableVertexAttribArray(1);
        let shadows = crate::render::foundations::enabled();
        if shadows {
            glEnable(BLEND);
            glBlendFunc(0x302, 0x303);
        }
        glDrawArrays(4, 0, self.data.len() as i32);
        if shadows {
            glDisable(BLEND);
        }
        glDisableVertexAttribArray(0);
        glDisableVertexAttribArray(1);
        glBindBuffer(ARRAY, 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unique_homes_and_reversible_stream() {
        let mut owners = std::collections::HashSet::new();
        let mut life = Life::default();
        let q = crate::quality::Settings::default().resolve(100, 1088, 500);
        for group in GROUPS {
            assert!(owners.insert(group.owner()));
            assert!((0..50).any(|t| group.encounter(t as f32) > 0.9));
            let [x, z] = group.home;
            let edge = (x / 96.).floor() * 96.;
            life.geometry([edge - 0.01, z], 2., 5., q.detail);
            let first = life.data.clone();
            assert!(first.len() < 30000 && !first.is_empty());
            life.geometry([edge + 0.01, z], 2., 5., q.detail);
            assert_eq!(first.len(), life.data.len());
            life.geometry([0., 9000.], 2., 15., q.detail);
            life.geometry([edge - 0.01, z], 2., 5., q.detail);
            assert!(first == life.data);
        }
    }
}
