// Costume pieces attach to the same head, chest and belt frames at every pose.
use super::*;
impl Model<'_> {
    pub(super) fn helmet(&mut self, b: Bone, role: Role) {
        self.loft(
            b,
            12,
            &[
                [-0.233, 0., 0.],
                [-0.217, 0.154, 0.157],
                [-0.154, 0.226, 0.207],
                [-0.03, 0.265, 0.238],
                [0.092, 0.256, 0.232],
                [0.179, 0.197, 0.18],
                [0.234, 0.094, 0.095],
                [0.248, 0., 0.],
            ],
            IVORY,
        );
        // A convex blue faceplate, with a separate inset seal and sky glint.
        for border in [true, false] {
            let seg = if self.lod == 2 { 10 } else { 6 };
            let edge = if border { 1.13 } else { 1.074 };
            let pt = |i: usize, j: usize| {
                let a = (2. * i as f32 / seg as f32 - 1.) * edge;
                let (s, c) = a.sin_cos();
                let y = [-0.109 - 0.021 * c, -0.012, 0.066 + 0.023 * c][j];
                let r = [0.235, 0.264, 0.249][j] + if border { 0. } else { 0.006 };
                [s * r, y * if border { 1.105 } else { 1. }, c * r + 0.013]
            };
            for i in 0..seg {
                for j in 0..2 {
                    self.panel(
                        b,
                        [pt(i, j), pt(i + 1, j), pt(i + 1, j + 1), pt(i, j + 1)],
                        if border { INK } else { VISOR },
                    );
                }
            }
        }
        if self.lod > 0 {
            self.panel(
                b,
                [
                    [0.041, -0.045, 0.284],
                    [0.109, 0.007, 0.267],
                    [0.119, 0.079, 0.25],
                    [0.055, 0.081, 0.271],
                ],
                GLINT,
            );
            for s in [-1., 1.] {
                let ear = b.child([s * 0.258, -0.02, -0.012]).roll(-s * FRAC_PI_2);
                self.drum(ear, 0.074, 0.052, GOLD);
                if self.lod == 2 {
                    self.drum(ear.child([0., 0.029, 0.]), 0.05, 0.009, SUN);
                }
            }
        }
        match role {
            Builder => {
                self.loft(
                    b,
                    12,
                    &[
                        [0.072, 0., 0.],
                        [0.072, 0.312, 0.32],
                        [0.101, 0.32, 0.324],
                        [0.122, 0.276, 0.264],
                        [0.22, 0.223, 0.215],
                        [0.285, 0.115, 0.12],
                        [0.29, 0., 0.],
                    ],
                    AMBER,
                );
                self.bevel(
                    b.child([0., 0.234, 0.008]).pitch(-0.05),
                    [0.102, 0.136, 0.371],
                    GOLD,
                );
                if self.lod > 0 {
                    self.bevel(
                        b.child([0., 0.19, 0.213]).pitch(-0.47),
                        [0.108, 0.166, 0.071],
                        AMBER,
                    );
                    for s in [-1., 1.] {
                        self.bevel(
                            b.child([s * 0.173, 0.185, 0.]).roll(-s * 0.7),
                            [0.053, 0.139, 0.274],
                            GOLD,
                        );
                    }
                }
            }
            Grower => {
                self.loft(
                    b,
                    14,
                    &[
                        [0.041, 0., 0.],
                        [0.041, 0.442, 0.412],
                        [0.079, 0.431, 0.409],
                        [0.126, 0.275, 0.26],
                        [0.273, 0.167, 0.152],
                        [0.301, 0., 0.],
                    ],
                    STRAW,
                );
                self.loft(b, 14, &[[0.116, 0.284, 0.269], [0.169, 0.25, 0.236]], HIDE);
            }
            _ => (),
        }
    }
    pub(super) fn torso(&mut self, b: Bone, p: Pose) {
        let coat = p.role.coat();
        let trim = p.role.trim();
        self.loft(
            b,
            8,
            &[
                [-0.056, 0., 0.],
                [-0.055, 0.181, 0.126],
                [0.07, 0.163, 0.115],
                [0.331, 0.224, 0.142],
                [0.41, 0.189, 0.115],
                [0.441, 0., 0.],
            ],
            coat,
        );
        self.drum(b.child([0., 0.447, 0.]), 0.126, 0.136, JOINT);
        if p.role != Hauler {
            self.panel(
                b,
                [
                    [-0.095, 0.04, 0.13],
                    [0.095, 0.04, 0.13],
                    [0.145, 0.342, 0.152],
                    [-0.145, 0.342, 0.152],
                ],
                IVORY,
            );
        }
        if p.role == Grower {
            self.loft(b, 8, &[[-0.238, 0.277, 0.196], [0.07, 0.172, 0.126]], SAGE);
            self.panel(
                b,
                [
                    [-0.143, -0.247, 0.212],
                    [0.143, -0.247, 0.212],
                    [0.102, 0.064, 0.135],
                    [-0.102, 0.064, 0.135],
                ],
                IVORY,
            );
        }
        for s in [-1., 1.] {
            if self.lod > 0 {
                self.cube(
                    b.child([s * 0.149, 0.293, 0.112])
                        .roll(-s * 0.23)
                        .pitch(0.19),
                    [0.052, 0.264, 0.066],
                    if p.role == Hauler { LINING } else { LEATHER },
                );
                self.cube(
                    b.child([s * 0.177, 0.39, 0.]),
                    [0.066, 0.057, 0.265],
                    if p.role == Hauler { LINING } else { LEATHER },
                );
                if p.role == Builder || p.role == Founder {
                    self.bevel(
                        b.child([s * 0.197, -0.026, 0.009]).roll(-s * 0.14),
                        [0.115, 0.186, 0.209],
                        if p.role == Builder { HIDE } else { IVORY },
                    );
                    if p.role == Builder {
                        self.cube(
                            b.child([s * 0.246, -0.014, 0.009]),
                            [0.033, 0.079, 0.222],
                            LEATHER,
                        );
                        if s > 0. {
                            for i in 0..2 {
                                let rule = b
                                    .child([0.19 + i as f32 * 0.048, 0.092, 0.092])
                                    .roll(-0.26 - i as f32 * 0.16);
                                self.cube(rule, [0.04, 0.235, 0.025], STRAW);
                                if self.lod == 2 {
                                    for j in 0..5 {
                                        self.cube(
                                            rule.child([-0.006, j as f32 * 0.028, 0.016]),
                                            [0.024, 0.006, 0.007],
                                            LEATHER,
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        self.loft(
            b,
            8,
            &[[-0.02, 0.19, 0.149], [0.078, 0.188, 0.139]],
            LEATHER,
        );
        self.bevel(b.child([0., 0.031, 0.154]), [0.106, 0.086, 0.037], GOLD);
        if p.role == Founder {
            self.loft(
                b,
                10,
                &[
                    [0.32, 0.225, 0.187],
                    [0.392, 0.281, 0.191],
                    [0.471, 0.177, 0.169],
                    [0.48, 0., 0.],
                ],
                JADE,
            );
            self.pack(b);
            self.scarf(b, p);
        } else {
            self.loft(
                b,
                8,
                &[
                    [0.339, 0.187, 0.177],
                    [0.414, 0.204, 0.168],
                    [0.456, 0.144, 0.139],
                ],
                trim,
            );
        }
        let pin = b.child([0., 0.348, 0.199]).roll(PI * 0.25);
        self.bevel(pin, [0.113, 0.113, 0.049], GOLD);
        if self.lod > 0 {
            self.cube(pin.child([0., 0., 0.03]), [0.061, 0.061, 0.013], SUN);
        }
    }
    fn pack(&mut self, b: Bone) {
        let bag = b.child([0., 0.192, -0.209]);
        self.bevel(bag, [0.392, 0.414, 0.225], LEATHER);
        self.bevel(bag.child([0., -0.031, -0.078]), [0.351, 0.32, 0.136], HIDE);
        self.bevel(
            bag.child([0., 0.088, -0.122]).pitch(0.045),
            [0.375, 0.164, 0.089],
            OAK,
        );
        self.bevel(
            bag.child([0., 0.013, -0.174]).roll(PI * 0.25),
            [0.075, 0.075, 0.035],
            GOLD,
        );
        let roll = bag.child([0., 0.228, -0.041]).roll(FRAC_PI_2);
        self.drum(roll, 0.082, 0.51, STRAW);
        for s in [-1., 1.] {
            self.drum(roll.child([0., s * 0.15, 0.]), 0.087, 0.046, LEATHER);
            if self.lod > 0 {
                self.drum(roll.child([0., s * 0.258, 0.]), 0.058, 0.012, HIDE);
                self.drum(roll.child([0., s * 0.268, 0.]), 0.042, 0.009, LINING);
            }
        }
        let flask = bag.child([-0.213, -0.055, -0.056]);
        self.loft(
            flask,
            8,
            &[
                [-0.11, 0., 0.],
                [-0.105, 0.06, 0.059],
                [0.058, 0.06, 0.059],
                [0.091, 0.034, 0.034],
                [0.095, 0., 0.],
            ],
            SEA,
        );
        self.drum(flask.child([0., 0.104, 0.]), 0.035, 0.032, GOLD);
        if self.lod > 0 {
            self.drum(flask.child([0., 0.018, 0.]), 0.064, 0.029, TEAL);
            self.cube(
                bag.child([0., -0.082, -0.148]),
                [0.041, 0.139, 0.017],
                LEATHER,
            );
        }
    }
    fn scarf(&mut self, b: Bone, p: Pose) {
        let fly = (p.pace * 0.46 + p.run * 0.4 + p.air * 0.68 + p.swim * 0.75).min(1.);
        let wave = p.time * (3.6 + 0.5 * p.wind);
        let n = if self.lod == 0 { 2 } else { 6 };
        let mut last = [ZERO; 2];
        for j in 0..=n {
            let u = j as f32 / n as f32;
            let swish = (wave - u * 5.).sin();
            let x = 0.14
                + (0.529 - 0.246 * fly) * u.sin()
                + u * (0.065 * swish + 0.12 * p.wind + 0.21 * p.drift);
            let y =
                0.456 - u * (0.5 - 0.37 * fly + 0.64 * p.swim) + u * (0.045 + 0.057 * fly) * swish;
            let z = -0.115 - 0.36 * (u * 4.).min(1.) - u * (0.06 + 0.54 * fly - 0.69 * p.swim);
            let a = [x - 0.078, y + u * 0.036, z];
            let c = [
                x + 0.116,
                y + 0.066 + 0.053 * u * (wave - u * 6.).cos(),
                z + 0.099 - 0.095 * fly,
            ];
            if j > 0 {
                self.panel(
                    b,
                    [last[0], a, c, last[1]],
                    if j == n {
                        [JADE, AMBER, PURPLE][p.crest]
                    } else {
                        JADE
                    },
                );
            }
            last = [a, c];
        }
        triangle(
            self.v,
            b.p(last[0]),
            b.p(add(last[0], [0.06, -0.12, -0.08])),
            b.p(last[1]),
            JADE,
        );
    }
}
