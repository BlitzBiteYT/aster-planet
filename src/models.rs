// Close range models. Rings are rotated and uneven so neighbouring faces
// describe real changes in the surface instead of coplanar subdivisions.
use super::{solid, triangle, Point, Vertex, TAU};

fn crown(v: &mut Vec<Vertex>, center: Point, span: Point, mat: f32, phase: f32) {
    let [x, y, z] = center;
    let [rx, ry, rz] = span;
    let point = |i: usize, layer: usize| {
        let (height, radius, twist) = [
            (-1., 0., 0.),
            (-0.47, 0.93, 0.),
            (0.23, 1., 0.36),
            (0.8, 0.62, 0.09),
            (1., 0., 0.),
        ][layer];
        let a = (i % 8) as f32 * TAU / 8. + twist + phase;
        let r = radius * (1. + 0.13 * (3. * a + height).cos());
        [
            x + rx * (r * a.cos() + 0.15 * height),
            y + ry * (height + 0.18 * r * (5. * a + phase).sin()),
            z + rz * (r * a.sin() - 0.09 * height),
        ]
    };
    for j in 0..4 {
        for i in 0..8 {
            let (a, b, c, d) = (
                point(i, j),
                point(i + 1, j),
                point(i, j + 1),
                point(i + 1, j + 1),
            );
            if j != 0 {
                triangle(v, a, c, b, mat);
            }
            if j != 3 {
                triangle(v, b, c, d, mat);
            }
        }
    }
}

fn palm(v: &mut Vec<Vertex>) {
    let mut trunk = Vec::new();
    for j in 0..=9 {
        let t = j as f32 / 9.;
        trunk.push([
            0.9 * t * t,
            -0.65 + 5.88 * t,
            0.19 * (0.5 * TAU * t).sin(),
            0.32 - 0.19 * t + 0.025 * (16. * t).cos(),
        ]);
    }
    solid(v, 8, 0., &trunk);
    // Fold each blade around a curved spine. Split the margins into
    // alternating leaflets to leave triangular notches in the silhouette.
    for i in 0..15 {
        let a = i as f32 * 2.4;
        let (s, c) = a.sin_cos();
        let bend = (i as f32 * 1.7).sin();
        let high = i % 2 == 0;
        let leaf = |t: f32, w: f32| {
            let r = t * ((if high { 2.64 } else { 3.23 }) + 0.27 * bend);
            let y = 5.12
                + if high {
                    3.41 * t - 2.95 * t * t
                } else {
                    1.65 * t - 2.95 * t * t
                };
            let u = w + 0.48 * bend * t * t;
            [
                0.9 + c * r - s * u,
                y + 0.33 * t * bend - w.abs() * 0.62,
                s * r + c * u,
            ]
        };
        for side in [-1., 1.] {
            for j in 0..5 {
                let t = j as f32 / 5.;
                let e = t + 0.2;
                let width = |u: f32| (u * TAU * 0.5).sin().max(0.) * side * (0.56 + 0.09 * bend);
                let p = leaf(t, 0.);
                let q = leaf(e, 0.);
                let edge = leaf(t + 0.072, width(t) * 0.76);
                let tip = leaf(e + 0.035, width(e));
                if j != 4 {
                    triangle(v, p, q, tip, 1.);
                }
                if j != 0 {
                    triangle(v, p, if j == 4 { q } else { tip }, edge, 1.);
                }
            }
        }
    }
    for i in 0..3 {
        let (s, c) = (2.1 * i as f32).sin_cos();
        solid(
            v,
            5,
            0.,
            &[
                [0.9 + s * 0.18, 4.67, c * 0.18, 0.],
                [0.9 + s * 0.18, 4.87, c * 0.18, 0.15],
                [0.9 + s * 0.18, 5.09, c * 0.18, 0.],
            ],
        );
    }
}

pub(super) fn detailed(v: &mut Vec<Vertex>, kind: usize) {
    match kind {
        0 | 5 => {
            let flat = kind == 5;
            solid(
                v,
                8,
                0.,
                &[
                    [0., -0.7, 0., 0.46],
                    [0.16, 0.55, 0.04, 0.32],
                    [0.38, 2.42, 0., 0.24],
                    [-0.18, 4.38, 0., 0.14],
                ],
            );
            for j in 0..5 {
                let (s, c) = (j as f32 * 2.4).sin_cos();
                let r = if flat { 2.15 } else { 1.46 };
                let [x, z] = [c * r, s * r * 0.88];
                let y = 4.15 + 0.42 * c;
                solid(
                    v,
                    5,
                    0.,
                    &[
                        [0.32, 2.07, 0., 0.16],
                        [x * 0.52, 3.3, z * 0.52, 0.105],
                        [x, y, z, 0.06],
                    ],
                );
                let span = if flat {
                    [2.17, 0.86, 1.86]
                } else {
                    [1.57, 1.27, 1.48]
                };
                crown(v, [x, y, z], span, 1., s);
            }
            crown(
                v,
                [0., if flat { 4.88 } else { 5.14 }, 0.],
                if flat {
                    [2.74, 0.8, 2.46]
                } else {
                    [2.21, 1.67, 1.89]
                },
                1.,
                0.4,
            );
        }
        1 => {
            for (p, r, t) in [
                ([0., 0.11, 0.], [1.04, 0.81, 0.94], 0.1),
                ([0.83, -0.03, 0.42], [0.55, 0.52, 0.47], 0.34),
                ([-0.86, -0.035, 0.49], [0.43, 0.34, 0.35], 1.63),
                ([0.23, 0., -0.87], [0.35, 0.21, 0.28], 0.89),
            ] {
                crown(v, p, r, 2., t);
            }
        }
        2 => {
            for i in 0..7 {
                let a = i as f32 * 2.4;
                let (s, c) = a.sin_cos();
                let h = 0.37 + 0.14 * (a * 1.6).cos();
                let leaf = |t: f32, w: f32| {
                    let r = 0.074 + 0.21 * t * t;
                    [r * c - s * w, h * t - 0.063 - w.abs() * 0.55, r * s + c * w]
                };
                for side in [-0.047, 0.047] {
                    triangle(v, leaf(0., 0.), leaf(0.52, 0.), leaf(0.49, side), 3.);
                    triangle(v, leaf(0.49, side), leaf(0.52, 0.), leaf(1., 0.), 3.);
                }
            }
        }
        3 => palm(v),
        4 => {
            solid(
                v,
                8,
                0.,
                &[
                    [0., -0.75, 0., 0.4],
                    [0.06, 2., 0., 0.26],
                    [0., 7., 0., 0.11],
                ],
            );
            for j in 0..5 {
                let y = 1.69 + j as f32 * 1.25;
                let r = 2.16 - j as f32 * 0.31;
                solid(
                    v,
                    9,
                    1.,
                    &[
                        [0., y - 0.4, 0., 0.],
                        [0., y, 0., r],
                        [0.12, y + 0.9, 0., r * 0.68],
                        [0., y + 2.54, 0., 0.],
                    ],
                );
                for i in 0..6 {
                    let (s, c) = (i as f32 * TAU / 6. + y).sin_cos();
                    solid(
                        v,
                        4,
                        1.,
                        &[
                            [s * r, y - 0.32, c * r, 0.],
                            [s * r * 0.76, y, c * r * 0.76, r * 0.37],
                            [s * r * 0.18, y + 1.57, c * r * 0.18, 0.],
                        ],
                    );
                }
            }
        }
        _ => {
            solid(
                v,
                10,
                1.,
                &[
                    [0., -0.45, 0., 0.32],
                    [0.03, 1.5, 0., 0.27],
                    [0., 2.94, 0., 0.28],
                    [0., 3.13, 0., 0.18],
                    [0., 3.21, 0., 0.],
                ],
            );
            for (x, y) in [(-0.65, 1.85), (0.68, 2.4)] {
                solid(
                    v,
                    8,
                    1.,
                    &[
                        [0., 0.83, 0., 0.16],
                        [x * 0.85, 1.09, 0., 0.205],
                        [x, 1.3, 0., 0.19],
                        [x, y, 0., 0.19],
                        [x, y + 0.16, 0., 0.11],
                        [x, y + 0.21, 0., 0.],
                    ],
                );
                crown(v, [x, y + 0.22, 0.], [0.13, 0.13, 0.13], 2., 0.);
            }
        }
    }
    if kind != 2 {
        let r = [3.1, 1.6, 0., 2.6, 2.75, 4.1, 1.2][kind];
        solid(
            v,
            12,
            if kind == 1 { -2. } else { -1. },
            &[[0., 0., 0., 0.], [0., 1., 0., r]],
        );
    }
}

// Keep branch tips and the outer profile identical in both meshes. Only
// split faces and add small leaves on the near model.
pub(super) fn woodland(v: &mut Vec<Vertex>, kind: usize, near: bool) {
    let sides = if near { 8 } else { 4 };
    let foliage = |v: &mut Vec<Vertex>, center: Point, span: Point, phase: f32| {
        if near {
            crown(v, center, span, 1., phase);
        } else {
            let [x, y, z] = center;
            let [w, h, d] = span;
            let first = v.len();
            solid(
                v,
                5,
                1.,
                &[
                    [x, y - h, z, 0.],
                    [x, y, z, w],
                    [x + 0.14 * w, y + h, z, 0.],
                ],
            );
            for a in &mut v[first..] {
                a[2] = z + (a[2] - z) * d / w;
            }
        }
    };
    let shadow = match kind {
        // An open fork with staggered, overlapping broadleaf crowns.
        9 => {
            solid(
                v,
                sides,
                0.,
                &[
                    [0., -0.7, 0., 0.39],
                    [0.1, 2.6, 0., 0.27],
                    [-0.42, 5.7, 0.1, 0.14],
                ],
            );
            for i in 0..4 {
                let a = i as f32 * 2.4;
                let (s, c) = a.sin_cos();
                let y = 4.2 + i as f32 * 0.63;
                let r = 1.95 - i as f32 * 0.31;
                solid(
                    v,
                    sides,
                    0.,
                    &[
                        [0., 2.1 + i as f32 * 0.42, 0., 0.18],
                        [c * r * 0.75, y - 0.85, s * r * 0.75, 0.12],
                        [c * r, y, s * r, 0.08],
                    ],
                );
                foliage(v, [c * r, y + 0.48, s * r], [1.96, 1.49, 1.75], a);
            }
            foliage(v, [-0.4, 7.45, 0.], [1.8, 1.35, 1.65], 1.);
            3.95
        }
        // Slender spire with swept, offset tiers.
        10 => {
            solid(v, sides, 0., &[[0., -0.65, 0., 0.27], [0., 8.5, 0., 0.11]]);
            for i in 0..5 {
                let t = i as f32;
                let y = 2.3 + t * 1.59;
                let r = 1.65 - 0.17 * t;
                solid(
                    v,
                    sides,
                    1.,
                    &[
                        [0., y - 0.52, 0., 0.21],
                        [0., y, 0., r],
                        [0.21 * t.sin(), y + 1.56, 0., 0.56 * r],
                        [0.13 * t.cos(), y + 3.38, 0., 0.],
                    ],
                );
            }
            2.4
        }
        // Umbrella tree with alternating shelves and an elevated fan.
        11 => {
            solid(
                v,
                sides,
                0.,
                &[
                    [0., -0.6, 0., 0.35],
                    [-0.32, 3.1, 0., 0.24],
                    [0.42, 6.75, 0., 0.15],
                ],
            );
            for (x, y, z, r) in [
                (-1.92, 4.1, 0.5, 2.27),
                (1.51, 5.14, -0.6, 2.52),
                (0.42, 6.67, 0., 2.97),
            ] {
                solid(v, sides, 0., &[[-0.24, 2.94, 0., 0.16], [x, y, z, 0.12]]);
                solid(
                    v,
                    sides + 2,
                    1.,
                    &[
                        [x, y - 0.17, z, 0.],
                        [x, y + 0.24, z, r],
                        [x, y + 0.69, z, r * 0.8],
                        [x, y + 1.08, z, 0.],
                    ],
                );
            }
            4.18
        }
        // Passable berry scrub. The low lobes sink into sloping ground.
        12 => {
            for (i, [x, y, z, r]) in [
                [0., 0.55, 0., 0.78],
                [-0.57, 0.32, 0.2, 0.54],
                [0.59, 0.38, 0.1, 0.62],
                [0.2, 0.27, -0.49, 0.48],
            ]
            .into_iter()
            .enumerate()
            {
                foliage(v, [x, y, z], [r, r * 0.86, r], i as f32);
            }
            if near {
                for i in 0..12 {
                    let a = i as f32 * 2.4;
                    let (s, c) = a.sin_cos();
                    let x = 0.56 * c;
                    let z = 0.52 * s;
                    let y = 1.01 + 0.13 * (a * 1.7).sin();
                    triangle(
                        v,
                        [x - 0.07 * s, y - 0.29, z + 0.07 * c],
                        [x + 0.09 * s, y - 0.29, z - 0.09 * c],
                        [x * 1.36, y + 0.15, z * 1.36],
                        1.,
                    );
                    if i % 2 == 0 {
                        solid(
                            v,
                            4,
                            1.3,
                            &[[x, y - 0.08, z, 0.], [x, y, z, 0.088], [x, y + 0.08, z, 0.]],
                        );
                    }
                }
            }
            1.4
        }
        _ => unreachable!(),
    };
    solid(v, sides + 2, -1., &[[0., 0., 0., 0.], [0., 1., 0., shadow]]);
}
