// Hand-composed silhouettes sit in the same metre coordinates as the tour.
// They remain navigation aids even with the shortest foliage distance.
use super::*;

pub(super) fn shard(v: &mut Vec<Vertex>, [x, h, z]: Point, r: f32, m: f32) {
    solid(
        v,
        5,
        m,
        &[
            [x - r * 0.4, h - r * 2., z, 0.],
            [x, h, z, r],
            [x + r * 0.35, h + r * 1.5, z, r * 0.68],
            [x + r * 0.83, h + r * 2.88, z, 0.],
        ],
    );
}
fn arch(v: &mut Vec<Vertex>, p: Pos, r: f32, lift: f32, moss: bool) {
    let [x, z] = p;
    let h = ground(p) + lift;
    for i in 0..=12 {
        let (s, c) = (i as f32 * TAU / 24.).sin_cos();
        let a = x + c * r;
        let b = h + s * r * 1.34;
        let d = r * (0.155 + 0.044 * (i as f32 * 2.7).cos());
        solid(
            v,
            6,
            0.,
            &[
                [a, b - d * 1.56, z, 0.6 * d],
                [a, b, z, d * 1.25],
                [a, b + d * 1.4, z, d * 0.85],
            ],
        );
        if !moss && i % 3 == 0 {
            shard(v, [a, b - d * 1.16, z], d * 0.32, 5.);
        }
        if moss {
            solid(
                v,
                6,
                1.,
                &[
                    [a, b + d * 0.64, z, d * 1.24],
                    [a, b + d * 1.42, z, d * 1.17],
                    [a, b + d * 1.83, z, 0.],
                ],
            );
            if i % 2 == 0 {
                shard(v, [a, b - d, z], d * 0.42, 1.);
            }
        }
    }
}

fn lodge(v: &mut Vec<Vertex>, p: Pos, t: f32, r: f32) {
    let [x, z] = p;
    let h = ground(p);
    let post = |dx: f32, y: f32, dz: f32, w: f32| [x + dx * r, h + y * r, z + dz * r, w * r];
    solid(
        v,
        6,
        0.,
        &[post(0., -4., 0., 1.54), post(0., 0.54, 0., 1.48)],
    );
    solid(
        v,
        6,
        11.,
        &[post(0., 0.54, 0., 1.25), post(0., 2.18, 0., 1.25)],
    );
    solid(
        v,
        6,
        13.,
        &[
            post(0., 2.06, 0., 1.76),
            post(0., 2.35, 0., 1.52),
            post(0., 3.79, 0., 0.07),
        ],
    );
    solid(
        v,
        5,
        12.,
        &[post(0., 3.54, 0., 0.06), post(0., 4.78, 0., 0.04)],
    );
    for side in [-1., 1.] {
        solid(
            v,
            4,
            12.,
            &[
                post(side * 0.66, 0.41, -0.91, 0.13),
                post(side * 0.66, 2.11, -0.91, 0.13),
            ],
        );
        solid(
            v,
            4,
            10.,
            &[
                post(side * 0.49, 1.26, -0.998, 0.16),
                post(side * 0.49, 1.74, -0.998, 0.16),
            ],
        );
    }
    solid(
        v,
        4,
        12.,
        &[post(0., 0.51, -0.98, 0.29), post(0., 1.79, -0.98, 0.29)],
    );
    triangle(
        v,
        [x, h + 4.73 * r, z],
        [x + 1.37 * r, h + 4.26 * r, z + r * 0.26 * (t * 3.1).sin()],
        [x, h + 4.01 * r, z],
        14.,
    );
}

pub(super) fn build(v: &mut Vec<Vertex>, t: f32, distance: impl Fn(Pos) -> f32) {
    if distance([-3790., -3510.]) < 1150. {
        for i in 0..3 {
            let k = i as f32;
            arch(
                v,
                [[-3885., -3490.], [-3720., -3420.], [-3585., -3310.]][i],
                [40., 62., 30.][i],
                47. + k * 19. + (t * 0.35 + k).sin() * 7.,
                false,
            );
        }
    }
    if distance([-5393., 2857.]) < 395. {
        arch(v, [-5393., 2857.], 4.8, 0., true);
    }
    if distance([3410., -4984.]) < 440. {
        for i in 0..7 {
            let k = i as f32;
            let x = 3407. + k * 0.76;
            let z = -4984.;
            let y = ground([x, z]);
            let h = 3.1 + 0.63 * k;
            solid(v, 6, 12., &[[x, y - 0.35, z, 0.17], [x, y + h, z, 0.11]]);
            solid(
                v,
                6,
                3.,
                &[[x, y + h - 0.73, z, 0.185], [x, y + h, z, 0.14]],
            );
            let wave = (t * 2.5 + k * 0.46).sin();
            triangle(
                v,
                [x, y + h, z],
                [x, y + h - 0.56, z],
                [x + 0.68, y + h - 0.58 + wave * 0.22, z + wave * 0.36],
                14.,
            );
        }
    }
    if distance([736., -4380.]) < 840. {
        for i in 0..11 {
            let k = i as f32;
            let x = 617. + k * 22.;
            let z = -4366. + (k * 3.2).cos() * 37.;
            shard(
                v,
                [
                    x,
                    ground([x, z]) + 29. + 21. * (k * 1.74).cos() + 3. * (t * 0.7 + k).sin(),
                    z,
                ],
                3. + 1.36 * k.cos(),
                6.,
            );
        }
    }
    if distance([5650., 3220.]) < 730. {
        for i in 0..16 {
            let a = i as f32 * 2.4;
            let x = 5655. + a.cos() * (43. + a);
            let z = 3220. + a.sin() * 32.;
            let h = ground([x, z]) + 0.41 + 0.25 * (t * 0.77 + a).cos();
            let r = 8. + 4. * (a * 4.1).cos();
            solid(
                v,
                6,
                7.,
                &[
                    [x, h - 2., z, r],
                    [x, h + 0.44, z, r * 0.92],
                    [x, h + 0.87, z, r * 0.69],
                ],
            );
        }
        for i in 0..10 {
            let f = (t * 0.22 + i as f32 * 0.1).fract();
            let x = 5656. + f * f * 12. + 1.4 * (t * 1.9 + f * 14.).sin();
            let r = 1.8 + f * 3.7;
            solid(
                v,
                6,
                15.,
                &[
                    [x, f * 21., 3210., r],
                    [x, 1. + f * 21., 3210., r * 1.32],
                    [x, 2.7 + f * 21., 3210., 0.],
                ],
            );
        }
    }
    if distance([4900., -1260.]) < 700. {
        for i in 0..15 {
            let k = i as f32;
            let (s, c) = (k * TAU / 15.).sin_cos();
            let x = 4893. + s * 49.;
            let z = -1251. + c * 41.;
            let r = 3.7 + 1.52 * (k * 2.5).cos();
            solid(
                v,
                5,
                8.,
                &[
                    [x, -2., z, r],
                    [x + s * r, 1.6 * r, z + c * r, r * 0.69],
                    [x + 2.6 * s * r, 3. * r, z + 2. * c * r, 0.],
                ],
            );
            shard(v, [x + 1., 1., z - 3.], r * 0.46, 9.);
        }
    }
    // A small way station marks the bend and gives the chimes a visible source.
    for [x, z, r] in crate::river::LODGES {
        if distance([x, z]) < 600. {
            lodge(v, [x, z], t, r);
        }
    }
}
