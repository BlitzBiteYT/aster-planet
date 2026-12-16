// All poses use metres, +Y up, +Z forward. Generate triangles in character
// space and move them into the wildlife batch once, after posing all bones.
use super::*;
use std::f32::consts::{FRAC_PI_2, PI};
#[path = "wardrobe.rs"]
mod wardrobe;

// Indices in life.vert. Keep team colours stable under each planet's tint.
const IVORY: f32 = 23.;
const LINING: f32 = 24.;
const INK: f32 = 25.;
const JOINT: f32 = 26.;
const LEATHER: f32 = 27.;
const HIDE: f32 = 28.;
const GOLD: f32 = 29.;
const TEAL: f32 = 30.;
const JADE: f32 = 31.;
const SEA: f32 = 32.;
const VISOR: f32 = 33.;
const GLINT: f32 = 34.;
const OCHRE: f32 = 35.;
const AMBER: f32 = 36.;
const SAGE: f32 = 37.;
const OLIVE: f32 = 38.;
const PURPLE: f32 = 39.;
const PLUM: f32 = 40.;
const STRAW: f32 = 41.;
const OAK: f32 = 42.;
const SPROUT: f32 = 43.;
const SHADE: f32 = 44.;
const SUN: f32 = 45.;

use Role::*;
impl Role {
    fn coat(self) -> f32 {
        match self {
            Founder => TEAL,
            Builder => OCHRE,
            Grower => SAGE,
            Hauler => PURPLE,
        }
    }
    fn trim(self) -> f32 {
        match self {
            Founder => JADE,
            Builder => AMBER,
            Grower => OLIVE,
            Hauler => PLUM,
        }
    }
}
type V = [f32; 3];
const ZERO: V = [0.; 3];
const X: V = [1., 0., 0.];
const Y: V = [0., 1., 0.];
const Z: V = [0., 0., 1.];
fn add(a: V, b: V) -> V {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn mul(a: V, b: f32) -> V {
    [a[0] * b, a[1] * b, a[2] * b]
}
fn dot(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V, b: V) -> V {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn unit(a: V) -> V {
    mul(a, dot(a, a).max(1e-12).sqrt().recip())
}
fn lerp(a: V, b: V, t: f32) -> V {
    add(a, mul(sub(b, a), t))
}
#[derive(Clone, Copy)]
struct Bone {
    at: V,
    x: V,
    y: V,
    z: V,
}
impl Bone {
    fn new(at: V) -> Self {
        Self {
            at,
            x: X,
            y: Y,
            z: Z,
        }
    }
    fn p(self, [x, y, z]: V) -> V {
        add(
            self.at,
            add(mul(self.x, x), add(mul(self.y, y), mul(self.z, z))),
        )
    }
    fn child(self, p: V) -> Self {
        Self {
            at: self.p(p),
            ..self
        }
    }
    fn yaw(self, a: f32) -> Self {
        let (s, c) = a.sin_cos();
        Self {
            x: sub(mul(self.x, c), mul(self.z, s)),
            z: add(mul(self.z, c), mul(self.x, s)),
            ..self
        }
    }
    fn pitch(self, a: f32) -> Self {
        let (s, c) = a.sin_cos();
        Self {
            y: add(mul(self.y, c), mul(self.z, s)),
            z: sub(mul(self.z, c), mul(self.y, s)),
            ..self
        }
    }
    fn roll(self, a: f32) -> Self {
        let (s, c) = a.sin_cos();
        Self {
            x: add(mul(self.x, c), mul(self.y, s)),
            y: sub(mul(self.y, c), mul(self.x, s)),
            ..self
        }
    }
    fn along(a: V, b: V) -> Self {
        let y = unit(sub(b, a));
        let x = unit(cross(y, if y[2].abs() < 0.95 { Z } else { Y }));
        Self {
            at: a,
            x,
            y,
            z: cross(x, y),
        }
    }
}
fn hinge(start: V, end: V, pole: V, length: f32) -> V {
    let axis = sub(end, start);
    let bend = unit(sub(
        pole,
        mul(axis, dot(pole, axis) / dot(axis, axis).max(0.00001)),
    ));
    let extension = (length * length - dot(axis, axis) * 0.25).max(0.).sqrt();
    add(lerp(start, end, 0.5), mul(bend, extension))
}

// One rigid frame drives the case and both wrist targets. Lead with the
// drawing hand, turn the case clear of the belt, then absorb its weight.
fn held_tablet(t: f32, breath: f32) -> Bone {
    let draw = smooth((t - 0.21) / 0.42);
    let meet = smooth((t - 0.42) / 0.46);
    let raise = smooth((t - 0.47) / 0.40);
    let settle = smooth((t - 0.85) / 0.15);
    let center = [
        (0.195 + 0.235 * draw) * (1. - meet),
        1.027 - 0.036 * (PI * draw).sin() + 0.269 * raise - 0.031 * settle + 0.007 * breath,
        -0.179 + 0.486 * draw + 0.105 * meet - 0.019 * settle,
    ];
    Bone::new(center)
        .yaw(FRAC_PI_2 * (1. - smooth((t - 0.38) / 0.41)))
        .roll(-0.24 * (PI * meet).sin())
        .pitch(0.86 * raise - 0.09 * settle + 0.009 * breath * settle)
}

struct Model<'a> {
    v: &'a mut Mesh,
    lod: u8,
}
impl Model<'_> {
    fn panel(&mut self, b: Bone, pts: [V; 4], m: f32) {
        let [a, b, c, d] = pts.map(|p| b.p(p));
        quad(self.v, a, b, c, d, m);
    }
    // Elliptical cross-sections. Rings with zero radius close a pole.
    fn loft(&mut self, b: Bone, n: usize, profile: &[V], m: f32) {
        let n = match self.lod {
            0 => 4,
            1 => n.min(8),
            _ => n,
        };
        let mut previous = [ZERO; 16];
        let mut last = 0.;
        for (j, &[y, w, d]) in profile.iter().enumerate() {
            let mut row = [ZERO; 16];
            for (i, p) in row[..n].iter_mut().enumerate() {
                let (s, c) = if n == 4 {
                    [[-1., 1.], [1., 1.], [1., -1.], [-1., -1.]][i].into()
                } else {
                    (TAU * i as f32 / n as f32).sin_cos()
                };
                *p = b.p([s * w, y, c * d]);
            }
            if j > 0 {
                for i in 0..n {
                    let k = (i + 1) % n;
                    if last > 0. {
                        triangle(self.v, previous[i], previous[k], row[i], m)
                    }
                    if w > 0. {
                        triangle(self.v, row[i], previous[k], row[k], m)
                    }
                }
            }
            previous = row;
            last = w;
        }
    }
    fn drum(&mut self, b: Bone, r: f32, h: f32, m: f32) {
        let y = h * 0.5;
        self.loft(
            b,
            10,
            &[[-y, 0., 0.], [-y, r, r], [y, r, r], [y, 0., 0.]],
            m,
        )
    }
    fn segment(&mut self, a: V, b: V, ra: f32, rb: f32, m: f32) {
        let len = dot(sub(b, a), sub(b, a)).sqrt();
        if len < 0.0001 {
            return;
        }
        self.loft(
            Bone::along(a, b),
            6,
            &[[0., 0., 0.], [0., ra, ra], [len, rb, rb], [len, 0., 0.]],
            m,
        )
    }
    fn bevel(&mut self, b: Bone, [w, h, d]: V, m: f32) {
        let (w, h, d) = (w * 0.5, h * 0.5, d * 0.5);
        let r = (h * 0.26).min(w * 0.27).min(d * 0.32);
        if self.lod < 2 {
            self.cube(b, [w * 2., h * 2., d * 2.], m);
            return;
        }
        let mut last = [ZERO; 4];
        for (j, (y, a)) in [(-h, r), (-h + r, 0.), (h - r, 0.), (h, r)]
            .into_iter()
            .enumerate()
        {
            let row = [[-1., 1.], [1., 1.], [1., -1.], [-1., -1.]]
                .map(|[x, z]| b.p([x * (w - a), y, z * (d - a)]));
            if j == 0 {
                quad(self.v, row[0], row[3], row[2], row[1], m)
            } else {
                for i in 0..4 {
                    let k = (i + 1) % 4;
                    quad(self.v, last[i], last[k], row[k], row[i], m);
                }
            }
            last = row;
        }
        quad(self.v, last[0], last[1], last[2], last[3], m);
    }
    fn cube(&mut self, b: Bone, [w, h, d]: V, m: f32) {
        let p = |x: f32, y: f32, z: f32| b.p([x * w * 0.5, y * h * 0.5, z * d * 0.5]);
        let [a, b, c, d, e, f, g, h] = [
            p(-1., -1., -1.),
            p(1., -1., -1.),
            p(1., -1., 1.),
            p(-1., -1., 1.),
            p(-1., 1., -1.),
            p(1., 1., -1.),
            p(1., 1., 1.),
            p(-1., 1., 1.),
        ];
        for [a, b, c, d] in [
            [a, b, c, d],
            [e, h, g, f],
            [a, e, f, b],
            [d, c, g, h],
            [b, f, g, c],
            [a, d, h, e],
        ] {
            quad(self.v, a, b, c, d, m)
        }
    }
    // Both wrists attach to the same rigid frame. The rear spine and lens
    // face the observer when inspecting the founder from the front.
    fn tablet(&mut self, b: Bone, crest: usize) {
        let color = [JADE, AMBER, PURPLE][crest.min(2)];
        self.bevel(b, [0.394, 0.245, 0.042], IVORY);
        self.bevel(b.child([0., 0., -0.021]), [0.36, 0.212, 0.012], INK);
        self.cube(b.child([0., 0., -0.029]), [0.332, 0.188, 0.006], SEA);
        self.bevel(b.child([0., 0., 0.023]), [0.078, 0.21, 0.032], LEATHER);
        self.cube(
            b.child([0., 0., 0.043]).roll(0.785),
            [0.049, 0.049, 0.01],
            color,
        );
        self.bevel(b.child([0.135, 0.068, 0.023]), [0.073, 0.056, 0.018], INK);
        self.cube(b.child([0.145, 0.068, 0.033]), [0.024, 0.024, 0.01], GLINT);
        for s in [-1., 1.] {
            for t in [-1., 1.] {
                self.bevel(
                    b.child([s * 0.176, t * 0.104, 0.]),
                    [0.055, 0.056, 0.054],
                    JOINT,
                );
            }
        }
        self.cube(b.child([0.10, 0.125, 0.]), [0.043, 0.01, 0.018], GOLD);
    }
    fn glove(&mut self, hand: Bone, s: f32) {
        self.bevel(hand, [0.146, 0.163, 0.162], JOINT);
        if self.lod > 0 {
            self.bevel(hand.child([0., -0.03, 0.045]), [0.15, 0.11, 0.115], INK);
            self.bevel(
                hand.child([-s * 0.073, 0.016, 0.04]).pitch(0.5),
                [0.069, 0.10, 0.081],
                JOINT,
            );
        }
    }
}

impl Model<'_> {
    fn leg(&mut self, hip: V, ankle: V, foot: Bone, role: Role, s: f32) {
        let knee = hinge(hip, ankle, [0.18 * s, 0., 1.], 0.403);
        let top = role.coat();
        let trouser = if role == Hauler { PLUM } else { top };
        self.segment(hip, knee, 0.116, 0.091, trouser);
        self.segment(
            knee,
            ankle,
            0.087,
            0.077,
            if role == Builder { HIDE } else { trouser },
        );
        if self.lod > 0 {
            self.bevel(
                Bone::new(knee).yaw(s * 0.14),
                [0.182, 0.16, 0.193],
                if role == Founder { JOINT } else { LEATHER },
            );
            if role == Hauler {
                self.segment(hip, lerp(hip, knee, 0.7), 0.145, 0.133, PURPLE);
            }
        }
        self.segment(ankle, lerp(ankle, knee, 0.32), 0.101, 0.094, LEATHER);
        self.segment(
            lerp(ankle, knee, 0.28),
            lerp(ankle, knee, 0.53),
            0.116,
            0.109,
            IVORY,
        );
        self.bevel(
            foot.child([0., -0.042, 0.041]),
            [0.186, 0.155, 0.31],
            LEATHER,
        );
        if self.lod > 0 {
            self.bevel(foot.child([0., -0.107, 0.045]), [0.2, 0.06, 0.33], INK);
            self.bevel(
                foot.child([0., -0.067, 0.145]),
                [0.195, 0.095, 0.134],
                JOINT,
            );
        }
    }
    fn arm(&mut self, shoulder: V, hand: V, s: f32, role: Role, pole: V) {
        let elbow = hinge(shoulder, hand, pole, 0.308);
        let upper = if role == Founder { IVORY } else { role.coat() };
        let lower = if matches!(role, Founder | Hauler) {
            JOINT
        } else {
            LINING
        };
        self.segment(shoulder, elbow, 0.105, 0.078, upper);
        if self.lod > 0 {
            self.segment(
                lerp(shoulder, elbow, -0.12),
                lerp(shoulder, elbow, 0.13),
                0.071,
                0.11,
                upper,
            );
            self.segment(
                lerp(shoulder, elbow, 0.76),
                lerp(elbow, hand, 0.17),
                0.085,
                0.082,
                if role == Founder { INK } else { role.trim() },
            );
        }
        self.segment(elbow, hand, 0.078, 0.066, lower);
        self.segment(
            lerp(elbow, hand, 0.36),
            lerp(elbow, hand, 0.76),
            0.099,
            0.084,
            IVORY,
        );
        self.glove(Bone::along(hand, elbow), s);
    }
    fn cargo(&mut self, b: Bone, p: Pose) -> [V; 2] {
        if p.role == Grower {
            self.loft(
                b,
                10,
                &[
                    [-0.136, 0., 0.],
                    [-0.126, 0.174, 0.133],
                    [0.071, 0.229, 0.169],
                ],
                STRAW,
            );
            for h in [-0.05, 0.069] {
                let w = 0.222 + 0.27 * h;
                self.loft(
                    b,
                    10,
                    &[
                        [h - 0.03, w, 0.74 * w],
                        [h + 0.022, w, 0.74 * w],
                        [h + 0.022, 0., 0.],
                    ],
                    OAK,
                );
            }
            for i in 0..7 {
                let leaf = b
                    .yaw(i as f32 * 2.4)
                    .child([0., 0.072, 0.052])
                    .pitch(0.2 + 0.135 * i as f32);
                self.loft(
                    leaf,
                    5,
                    &[
                        [0., 0.024, 0.024],
                        [0.16, 0.084, 0.054],
                        [0.238 + 0.029 * (p.time + i as f32).sin(), 0., 0.],
                    ],
                    if i % 2 == 0 { SPROUT } else { SAGE },
                );
            }
            [-1., 1.].map(|s| b.p([s * 0.217, -0.04, 0.]))
        } else {
            self.cube(b, [0.501, 0.303, 0.324], LEATHER);
            for i in -1..=1 {
                self.bevel(
                    b.child([0., i as f32 * 0.117, 0.]),
                    [0.56, 0.097, 0.36],
                    if i == 0 { HIDE } else { OAK },
                );
            }
            if self.lod > 0 {
                for s in [-1., 1.] {
                    self.cube(b.child([s * 0.252, 0., 0.]), [0.041, 0.334, 0.343], HIDE);
                    for i in [-1., 1.] {
                        self.cube(
                            b.child([s * 0.217, 0.117 * i, 0.182]),
                            [0.02, 0.02, 0.01],
                            LEATHER,
                        );
                    }
                }
            }
            [-1., 1.].map(|s| b.p([s * 0.292, -0.039, 0.01]))
        }
    }
    fn figure(&mut self, p: Pose, terrain: [f32; 2]) {
        let breath = (p.time * 2.67).sin();
        let wave = p.phase.cos();
        let stride = p.pace * (1. - p.air) * (1. - p.swim);
        let crouch = p.bend.max(p.reach * 0.82) * (1. - p.air) * (1. - p.swim);
        let kneel = crouch * (p.role == Builder) as i32 as f32;
        let lift = (p.phase * 2.).cos() * stride * (0.024 + p.run * 0.025);
        let swing = wave * stride;
        let lean = 0.045 + stride * (0.093 + p.run * 0.39) + crouch * 0.83 - kneel * 0.28
            + p.air * 0.18
            - p.carry * 0.115;
        let lean = lean + (0.23 + 0.875 * p.pace - lean) * p.swim;
        let h = 0.952 - lift - 0.037 * stride - 0.094 * p.run - 0.46 * crouch - 0.167 * p.land
            + 0.007 * breath;
        // Eyes lead the shoulders on the draw. The hips counterbalance the
        // turn and the helmet settles towards the screen before the wrists.
        let t = p.tablet;
        let draw = smooth(t / 0.29) * (1. - smooth((t - 0.33) / 0.37));
        let attention = smooth(t / 0.24);
        let read = smooth((t - 0.34) / 0.43);
        let hip = [
            0.022 * p.phase.sin() * stride - 0.028 * draw,
            h - 0.027 * draw,
            -0.12 * crouch,
        ];
        let lean = lean + 0.052 * draw + 0.035 * read;
        let b = Bone::new(hip)
            .yaw(swing * 0.183 + 0.29 * draw)
            .roll(-p.drift * 0.18 - 0.073 * draw)
            .pitch(lean);
        let head = b
            .child([0., 0.706, 0.])
            .yaw(
                (p.turn + 0.094 * (p.time * 1.43).sin() - 0.115 * swing) * (1. - attention)
                    + 0.31 * draw
                    + 0.033 * read * (1.77 * p.time).sin(),
            )
            .pitch(
                p.look * (1. - attention) - lean * 0.85
                    + 0.26 * draw
                    + 0.40 * read
                    + 0.035 * (p.time * 1.78).sin()
                    + crouch * 0.49
                    + p.scan * 0.52
                    + 0.121 * p.swim,
            );
        let pelvis = Bone::new(hip).yaw(-swing * 0.17);
        self.bevel(
            pelvis.child([0., -0.04, 0.]),
            [0.339, 0.196, 0.235],
            p.role.coat(),
        );
        self.torso(b, p);
        self.helmet(head, p.role);
        let mut grips = [ZERO; 2];
        if matches!(p.role, Grower | Hauler) {
            let lifted = smooth(p.carry);
            let chest = if p.role == Grower { 0.101 } else { 0.158 };
            let box_at = lerp([0., 0.166, 0.606], b.p([0., chest, 0.411]), lifted);
            grips = self.cargo(Bone::new(box_at).pitch(-0.043 * lifted), p);
        }
        let task = p.work;
        let build = p.role == Builder;
        let grip = lerp(
            b.p([0.328, -0.232, 0.059]),
            [0.236, 0.515 + 0.206 * task, 0.571],
            kneel,
        );
        let hammer = Bone::new(grip).pitch(2.71 + (1.4 - task * 0.89 - 2.71) * kneel);
        if build {
            self.cube(hammer.child([0., 0.075, 0.]), [0.041, 0.374, 0.046], HIDE);
            self.bevel(hammer.child([0., 0.245, 0.]), [0.111, 0.129, 0.218], JOINT);
            self.cube(
                hammer.child([0., 0.244, 0.113]),
                [0.115, 0.112, 0.043],
                LINING,
            );
        }
        for (i, s) in [-1., 1.].into_iter().enumerate() {
            let phase = p.phase + if i == 0 { PI } else { 0. };
            let fore = phase.cos();
            let up = (-phase.sin()).max(0.);
            let step = fore * stride;
            let spread = if p.role == Hauler { 0.231 } else { 0.164 };
            let foot_x = (spread + 0.048 * crouch - 0.06 * stride) * s;
            let toe_pitch = up * stride * (0.33 + p.run * 0.64) * (-fore).max(0.);
            let mut ankle = [
                foot_x,
                0.137 + terrain[i] + up * stride * (0.172 + p.run * 0.223),
                step * (0.387 + 0.095 * p.run) + 0.034 * s + crouch * 0.055,
            ];
            ankle = lerp(
                ankle,
                if i == 0 {
                    [-0.18, 0.137, 0.204]
                } else {
                    [0.202, 0.128, -0.565]
                },
                kneel,
            );
            let jumping = if i == 0 {
                [-0.151, 0.521 + 0.082 * p.rise, 0.404]
            } else {
                [0.143, 0.225, -0.464]
            };
            ankle = lerp(ankle, jumping, p.air);
            let kick = (p.time * 8.3 + s * FRAC_PI_2).sin();
            ankle = lerp(
                ankle,
                [
                    s * 0.137,
                    h - 0.74 + 0.51 * p.pace + kick * 0.14 * p.pace,
                    -0.27 - 0.42 * p.pace + 0.1 * kick,
                ],
                p.swim,
            );
            let pitch = toe_pitch
                + p.air * if i == 0 { 0.16 } else { 0.9 }
                + p.swim * 1.17
                + kneel * if i == 0 { 0.02 } else { 0.94 };
            let foot = Bone::new(ankle).yaw(s * 0.12).pitch(pitch);
            self.leg(pelvis.p([s * 0.105, -0.034, 0.]), ankle, foot, p.role, s);
            let joint = b.p([s * 0.232, 0.32, 0.]);
            let reach = 0.372 + p.run * 0.112;
            let mut hand = add(
                joint,
                [
                    s * (0.098 + 0.013 * breath),
                    -0.552 + stride * (0.09 + 0.114 * fore * fore + 0.177 * p.run),
                    0.073 - step * reach + 0.057 * p.run,
                ],
            );
            let mut pole = [s * 0.44, -0.92, -1.];
            if matches!(p.role, Hauler | Grower) {
                let at_basket = if i == 1 && p.role == Grower {
                    0.34 + 0.66 * p.carry
                } else {
                    1.
                };
                let pick = [0.156, 0.21 + 0.29 * task, 0.55 + 0.12 * task];
                hand = lerp(pick, grips[i], at_basket);
            } else if build {
                hand = if i == 0 {
                    lerp(hand, [-0.192, 0.449, 0.762], crouch)
                } else {
                    hammer.at
                };
            } else if p.role == Founder {
                hand = lerp(
                    hand,
                    [s * 0.181, 0.2 + p.reach * 0.227 + 0.063 * s, 0.657],
                    p.reach,
                );
                let check = if i == 0 {
                    [-0.034, 1.263, 0.385]
                } else {
                    [0.092, 1.194, 0.33]
                };
                hand = lerp(hand, check, p.scan);
                if i == 0 && p.scan > 0.05 && p.tablet == 0. {
                    let reader = Bone::new(hand).pitch(-0.46);
                    self.bevel(reader.child([0., 0.03, 0.]), [0.22, 0.062, 0.166], INK);
                    self.cube(reader.child([0., 0.062, 0.]), [0.177, 0.01, 0.119], SEA);
                }
            }
            hand = lerp(
                hand,
                add(
                    joint,
                    [s * 0.301, 0.375 + p.rise * 0.112, 0.185 + s * 0.053],
                ),
                p.air,
            );
            let stroke = p.time * 5.4 + i as f32 * PI;
            let paddle = [
                s * (0.38 + 0.16 * stroke.cos()),
                0.14 + 0.387 * stroke.sin(),
                0.42 * stroke.cos(),
            ];
            let tread = [
                s * (0.486 + 0.035 * stroke.sin()),
                0.088 + 0.055 * stroke.cos(),
                0.204 * stroke.cos(),
            ];
            hand = lerp(hand, add(joint, lerp(tread, paddle, p.pace)), p.swim);
            pole = lerp(pole, [s, 0.3, 0.], p.swim);
            if p.tablet > 0. {
                let b = held_tablet(t, breath);
                if i == 0 && t > 0.19 {
                    self.tablet(b, p.crest);
                }
                let weight = if s > 0. {
                    smooth(t / 0.25)
                } else {
                    // The supporting hand rises ahead of contact, palm up.
                    hand = lerp(hand, [-0.27, 1.16, 0.30], smooth((t - 0.26) / 0.36));
                    smooth((t - 0.59) / 0.22)
                };
                pole = lerp(pole, [s * 0.62, -1., -0.19], weight);
                hand = lerp(hand, b.p([s * 0.199, -0.032, 0.]), weight);
            }
            self.arm(joint, hand, s, p.role, pole);
        }
    }
}

pub(super) struct Scene<'a> {
    pub g: &'a Game,
    pub eye: Pos,
    pub alt: f32,
    pub tier: i32,
    pub wind: f32,
}
impl Scene<'_> {
    fn ground(&self, at: Pos) -> f32 {
        self.g.deck(at).unwrap_or_else(|| floor(at))
    }
    fn actor(&self, v: &mut Mesh, p: Pose, at: Pos, yaw: f32, scale: f32) {
        let distance = dist(at, self.eye).hypot(self.alt);
        if distance > if self.tier == 1 { 54. } else { 101. } {
            return;
        }
        let lod = if distance
            < (if self.tier == 1 {
                5.
            } else if self.tier == 2 {
                8.
            } else {
                13.
            }) {
            2
        } else if distance < if self.tier == 1 { 16. } else { 32. } {
            1
        } else {
            0
        };
        let ground = self.ground(at);
        let up = if p.role == Founder {
            self.g.jump - p.swim * (1.354 - 0.327 * p.pace + 0.037 * (p.time * 4.6).sin())
        } else {
            0.
        };
        let terrain = if p.air > 0.01 || p.swim > 0.01 || lod == 0 {
            [0.; 2]
        } else {
            [-1., 1.].map(|s| {
                let z = p.phase.cos() * p.pace * s * 0.38;
                let q = shifted(at, yaw, s * 0.147 * scale, z * scale);
                ((self.ground(q) - ground) / scale).clamp(-0.132, 0.132)
            })
        };
        if p.swim < 0.1 && lod > 0 {
            // Contact ellipse follows the slope and stays on the ground during a jump.
            let at_y = ground + 0.027;
            for i in 0..10 {
                let edge = |n: i32| {
                    let (s, c) = (TAU * n as f32 / 10.).sin_cos();
                    let p = shifted(
                        at,
                        yaw,
                        s * 0.458 * scale,
                        c * (0.382 + p.pace * 0.26) * scale,
                    );
                    [p[0], self.ground(p) + 0.019, p[1]]
                };
                // Interpolate opacity from the patch centre to a soft rim.
                let alpha = 1. - (up * 0.44).clamp(0., 0.78);
                v.push([at[0], at_y, at[1], 0., alpha, 0., SHADE]);
                for [x, y, z] in [edge(i), edge(i + 1)] {
                    v.push([x, y, z, 0., 0.001, 0., SHADE]);
                }
            }
        }
        let first = v.len();
        let mut kit = Model { v, lod };
        if p.role == Builder && lod != 0 {
            let frame = Bone::new([0., 0., 0.842]);
            for x in [-0.296, 0.296] {
                kit.cube(frame.child([x, 0.217, 0.]), [0.078, 0.441, 0.085], HIDE);
            }
            kit.bevel(frame.child([0., 0.389, 0.]), [0.701, 0.119, 0.112], OAK);
        }
        kit.figure(p, terrain);
        let (s, c) = yaw.sin_cos();
        let width = match p.role {
            Hauler => 1.141,
            Builder => 1.042,
            Grower => 0.974,
            Founder => 1.,
        };
        for a in &mut v[first..] {
            let [x, h, z, n, b, d, _] = *a;
            a[0] = at[0] + (x * width * c + z * s) * scale;
            a[1] = ground + up + h * scale;
            a[2] = at[1] + (z * c - x * width * s) * scale;
            a[3] = n / width * c + d * s;
            a[4] = b;
            a[5] = d * c - n / width * s;
        }
    }
    pub(super) fn draw(&self, v: &mut Mesh) {
        let g = self.g;
        if self.alt > 105. {
            return;
        }
        self.g
            .residents(Some(self.eye), |_, mut pose, at, yaw, size| {
                pose.wind = self.wind;
                self.actor(v, pose, at, yaw, size);
            });
        if !g.walking {
            return;
        }
        let m = &g.gait;
        let work = pulse(m.reach, 0.42, 0.42) * (1. - m.air) * (1. - m.swimming);
        let scan = pulse(m.scan, 0.26, 0.22) * (1. - m.air) * (1. - m.swimming);
        let toward = |at: Pos| (at[0] - g.feet[0]).atan2(at[1] - g.feet[1]);
        let yaw = m.yaw + delta(m.yaw, toward(g.burst.at)) * work * (1. - m.pace);
        let gaze = g.scan.map_or(g.heading, |t| toward(t.at));
        let pose = Pose {
            role: Founder,
            time: g.tick,
            phase: m.phase,
            pace: m.pace,
            run: m.run,
            air: m.air,
            rise: (g.speed / 5.4).clamp(-1., 1.),
            land: (PI * m.landing).sin(),
            swim: m.swimming,
            reach: work,
            scan,
            tablet: m.tablet * (1. - m.swimming),
            look: if m.orbit.is_some() { 0. } else { g.look * 0.48 },
            turn: delta(yaw, gaze).clamp(-0.61, 0.61),
            drift: m.drift,
            wind: self.wind,
            crest: g.crest,
            ..Default::default()
        };
        if g.wet && dist(self.eye, g.feet) < 18. {
            // Waterline ripples trail the swimmer, anchored to the surface.
            let y = floor(g.feet) + 0.041;
            for lane in 0..3 {
                let age = (g.tick * 0.81 + lane as f32 / 3.).fract();
                let origin = shifted(g.feet, yaw, 0., -age * 1.6 * m.pace);
                let ring = |n: i32, r: f32| {
                    let a = n as f32 * TAU / 22.;
                    let q = shifted(origin, yaw, a.cos() * r, a.sin() * r * 0.74);
                    [q[0], y, q[1]]
                };
                for i in 0..22 {
                    if (i + lane) % 6 == 0 {
                        continue;
                    }
                    let r = 0.41 + age * 0.83;
                    let end = r + 0.044 * (1. - age);
                    quad(
                        v,
                        ring(i, r),
                        ring(i + 1, r),
                        ring(i + 1, end),
                        ring(i, end),
                        46.,
                    );
                }
            }
        }
        if g.chase > 1.6 || g.preview.is_some() {
            self.actor(v, pose, g.feet, yaw, 1.);
        } else if !g.third && m.tablet == 0. {
            self.first_person(v, pose);
        }
    }
    fn first_person(&self, v: &mut Mesh, p: Pose) {
        // Camera-space sleeves, with the view pitch applied before projection.
        let g = self.g;
        let cam = Bone::new([g.feet[0], self.ground(g.feet) + self.alt, g.feet[1]])
            .yaw(g.heading)
            .pitch(0.055 + g.look);
        let mut model = Model { v, lod: 2 };
        for (i, s) in [-1., 1.].into_iter().enumerate() {
            let swing = s * p.phase.cos() * p.pace;
            let mut wrist = [
                s * 0.272,
                -0.405 + 0.089 * swing + 0.085 * p.run + 0.196 * p.air,
                0.51 + 0.086 * swing,
            ];
            wrist = lerp(wrist, [s * 0.196, -0.214, 0.681], p.scan);
            wrist = lerp(wrist, [s * 0.162, -0.163 + 0.036 * s, 0.733], p.reach);
            if i == 0 && p.reach > 0.05 {
                let sample = cam.child([0., wrist[1] + 0.06, wrist[2]]);
                let size = 0.093 * p.reach;
                let material = match g.burst.kind {
                    WOOD => OAK,
                    STONE => LINING,
                    FOOD => SPROUT,
                    _ => SEA,
                };
                model.loft(
                    sample,
                    6,
                    &[
                        [-size, 0., 0.],
                        [-size * 0.4, size, size],
                        [size * 0.51, size * 0.86, size * 0.81],
                        [size, 0., 0.],
                    ],
                    material,
                );
            }
            let stroke = p.time * 5.4 + i as f32 * PI;
            wrist = lerp(
                wrist,
                [
                    s * (0.34 + 0.18 * stroke.cos()),
                    -0.168 + 0.115 * stroke.sin(),
                    0.46 + 0.15 * stroke.cos(),
                ],
                p.swim,
            );
            let hand = cam.child(wrist).pitch(-1.05);
            let elbow = cam.p([s * 0.41, -0.386, 0.158]);
            model.segment(elbow, hand.at, 0.108, 0.07, IVORY);
            model.glove(hand, s);
            if i == 0 && p.scan > 0.01 {
                let screen = cam.child(add(wrist, [0.196, 0.047, -0.017])).pitch(0.16);
                model.bevel(screen, [0.32, 0.176, 0.046], INK);
                model.cube(screen.child([0., 0., -0.026]), [0.277, 0.137, 0.008], VISOR);
                for i in -3..=3 {
                    model.cube(
                        screen.child([i as f32 * 0.034, 0., -0.031]),
                        [0.002, 0.119, 0.001],
                        TEAL,
                    );
                }
                if let Some(t) = g.scan {
                    let bearing = (t.at[0] - g.feet[0]).atan2(t.at[1] - g.feet[1]);
                    let dx = delta(g.heading, bearing).clamp(-1., 1.) * 0.115;
                    model.cube(
                        screen.child([dx, 0., -0.036]).roll(PI * 0.25),
                        [0.026, 0.026, 0.004],
                        SUN,
                    );
                }
                model.cube(
                    screen.child([0., (g.tick * 8.).sin() * 0.062, -0.034]),
                    [0.269, 0.004, 0.003],
                    SEA,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tablet_grips_follow_a_single_rigid_case() {
        let mut old = held_tablet(0., 0.);
        for i in 1..=120 {
            let b = held_tablet(i as f32 / 120., 0.);
            let wrist = |frame: Bone, sign: f32| frame.p([sign * 0.199, -0.032, 0.]);
            let span = sub(wrist(b, 1.), wrist(b, -1.));
            assert!((dot(span, span).sqrt() - 0.398).abs() < 0.00001);
            for side in [-1., 1.] {
                let d = sub(wrist(b, side), wrist(old, side));
                assert!(dot(d, d).sqrt() < 0.035);
            }
            old = b;
        }
        assert!(old.at[2] > 0.38 && old.at[1] > 1.24 && old.at[0].abs() < 0.001);
    }
    #[test]
    fn two_link_joints_keep_segment_length() {
        let start = [0., 1., 0.];
        let end = [0.04, 0.41, 0.33];
        let knee = hinge(start, end, Z, 0.4);
        for p in [start, end] {
            let d = sub(p, knee);
            assert!((dot(d, d) - 0.16).abs() < 1e-5);
        }
        assert!(knee[2] > 0.165);
    }
    #[test]
    fn finite_poses_and_graded_geometry() {
        let mut buffer = Vec::new();
        let mut counts = [0; 3];
        for role in [Founder, Builder, Grower, Hauler] {
            for lod in 0..=2 {
                for i in 0..60 {
                    let f = i as f32 / 60.;
                    let p = Pose {
                        role,
                        time: f * 12.,
                        phase: TAU * f,
                        pace: if i < 12 { 0. } else { 1. },
                        run: smooth(f * 4. - 1.),
                        bend: if role == Founder {
                            0.
                        } else {
                            pulse(f, 0.46, 0.31)
                        },
                        work: f,
                        carry: smooth(f * 2.),
                        swim: if role == Founder {
                            smooth(f * 6. - 5.)
                        } else {
                            0.
                        },
                        air: pulse(f * 5. - 2., 0.2, 0.2),
                        reach: pulse(f * 6., 0.35, 0.35),
                        crest: i % 3,
                        ..Default::default()
                    };
                    buffer.clear();
                    Model {
                        v: &mut buffer,
                        lod,
                    }
                    .figure(p, [-0.08, 0.03]);
                    assert_eq!(buffer.len() % 3, 0);
                    assert!(buffer
                        .iter()
                        .all(|v| v.iter().all(|x| x.is_finite()) && (23. ..=45.).contains(&v[6])));
                    assert!(buffer
                        .iter()
                        .all(|v| v[0].abs() < 1.6 && v[1] < 2.6 && v[2].abs() < 1.7));
                    counts[lod as usize] = counts[lod as usize].max(buffer.len() / 3);
                }
            }
        }
        println!("Maximum triangles per sampled figure by LOD {counts:?}");
        assert!(counts[0] < counts[1] && counts[1] < counts[2] && counts[2] < 3200);
    }
}
