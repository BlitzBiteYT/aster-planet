// Local metre-space kits, transformed into the existing wildlife batch. Leave
// the original environment and its vertex palette untouched outside play.
use super::*;
use crate::render::foundations::{self as game, *};
const BEAM: f32 = 12.;
const BRASS: f32 = 3.;
const CHALK: f32 = 11.;
const LAMP: f32 = 10.;
const STONE_MAT: f32 = 16.;
const GLASS: f32 = 17.;
const PINE: f32 = 18.;
const SHADOW: f32 = 19.;
const CLOTH: [f32; 3] = [14., 13., 20.];
const TILE: [f32; 3] = [4., 6., 21.];
type Mesh = Vec<Vertex>;
fn quad(v: &mut Mesh, a: Point, b: Point, c: Point, d: Point, m: f32) {
    triangle(v, a, b, c, m);
    triangle(v, a, c, d, m)
}
fn block(v: &mut Mesh, [x, y, z]: Point, [w, h, d]: Point, m: f32) {
    let p = |i: f32, j: f32, k: f32| [x + i * w * 0.5, y + j * h * 0.5, z + k * d * 0.5];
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
        quad(v, a, b, c, d, m)
    }
}
fn transform(v: &mut [Vertex], l: Lot) {
    let (s, c) = l.angle().sin_cos();
    for p in v {
        let [x, y, z, u, n, w, _] = *p;
        p[0] = l.at[0] + x * c + z * s;
        p[1] = l.y + y;
        p[2] = l.at[1] + z * c - x * s;
        p[3] = u * c + w * s;
        p[4] = n;
        p[5] = w * c - u * s;
    }
}
fn banner(v: &mut Mesh, [x, y, z]: Point, size: f32, m: f32, t: f32) {
    block(v, [x, y + size, z], [0.082, 2.4 * size, 0.082], BEAM);
    solid(
        v,
        6,
        BRASS,
        &[[x, y + size * 2.1, z, 0.14], [x, y + size * 2.55, z, 0.]],
    );
    let pt = |i: f32, j: f32| {
        [
            x + i * size,
            y + size * (2.1 - j - i * 0.08),
            z + 0.14 * i * (t * 3.2 + i * 4.).sin(),
        ]
    };
    for i in 0..6 {
        let a = i as f32 * 0.25;
        let b = a + 0.25;
        quad(
            v,
            pt(a, 0.),
            pt(a, 0.94),
            pt(b, 0.94),
            pt(b, 0.),
            if i == 5 { BRASS } else { m },
        );
    }
    let jewel = |i: f32, j: f32| {
        let mut p = pt(i, j);
        p[2] -= 0.065;
        p
    };
    quad(
        v,
        jewel(0.6, 0.12),
        jewel(0.93, 0.48),
        jewel(0.6, 0.84),
        jewel(0.27, 0.48),
        CHALK,
    );
}
fn roof(v: &mut Mesh, [x, y, z]: Point, w: f32, d: f32, h: f32, m: f32) {
    for s in [-1., 1.] {
        let e = z + s * d;
        triangle(v, [x - w, y, e], [x + w, y, e], [x, y + h, e], BEAM);
        let a = [x, y + h, z - s * (d + 0.34)];
        let b = [x, y + h, z + s * (d + 0.34)];
        let c = [x + s * (w + 0.36), y - 0.18, b[2]];
        let f = [c[0], c[1], a[2]];
        quad(v, a, b, c, f, m);
        block(v, [c[0], y - 0.24, z], [0.14, 0.16, 2. * d + 0.74], BRASS);
        for j in [0.33, 0.66] {
            block(
                v,
                [x + s * (w + 0.36) * j, y + h - (h + 0.18) * j, z],
                [0.06, 0.08, d * 2. + 0.66],
                m,
            );
        }
        block(v, [x, y + h * 0.41, e], [0.16, h * 0.82, 0.19], BRASS);
    }
    block(v, [x, y + h, z], [0.22, 0.24, d * 2. + 0.88], BRASS);
}
fn residence(v: &mut Mesh, l: Lot, t: f32, near: bool) {
    let [w, d] = l.size();
    let k = l.kind;
    let m = TILE[l.style];
    let accent = CLOTH[l.style];
    let kit = planet::read(|p| p.biome());
    let wall = match kit {
        3 | 5 => 3.,
        4 => 15.,
        _ => CHALK,
    };
    let h = match k {
        HALL => 3.7,
        PALACE => 6.,
        SCHOOL | HOSPITAL | FACTORY => 4.5,
        STORE => 1.85,
        _ => 2.7,
    } + 1.32 * (l.level - 1) as f32;
    let pitch = w * if kit == 4 { 0.84 } else { 0.52 };
    block(v, [0., h * 0.5, 0.], [2. * w - 0.48, h, 2. * d - 0.5], wall);
    block(v, [0., h - 0.1, 0.], [w * 2., 0.32, d * 2.], BEAM);
    roof(v, [0., h, 0.], w - 0.15, d - 0.14, pitch, m);
    if !near {
        return;
    }
    for s in [-1., 1.] {
        for a in [-1., 1.] {
            block(
                v,
                [s * (w - 0.24), h * 0.5, a * (d - 0.25)],
                [0.22, h, 0.22],
                BEAM,
            );
            let x = s * w * 0.55;
            let z = a * (d - 0.21);
            for i in 0..l.level {
                let y = 1.46 + i as f32 * 1.32;
                block(v, [x, y, z], [1.12, 1.18, 0.12], BEAM);
                block(v, [x, y, z + a * 0.07], [0.91, 0.92, 0.08], LAMP);
                block(v, [x, y, z + a * 0.13], [0.095, 0.95, 0.07], BEAM);
                block(v, [x, y + 0.12, z + a * 0.13], [1., 0.086, 0.07], BEAM);
                block(v, [x, y - 0.64, z], [1.34, 0.16, 0.47], accent);
            }
            block(
                v,
                [s * (w - 0.19), 1.5, a * d * 0.39],
                [0.14, 1.25, 1.05],
                GLASS,
            );
            block(
                v,
                [s * (w - 0.08), 1.5, a * d * 0.39],
                [0.12, 0.12, 1.25],
                BRASS,
            );
        }
        block(v, [s * (w - 0.19), h * 0.5, 0.], [0.17, h, 0.21], BEAM);
        block(v, [s * 0.79, 1.15, -d - 0.38], [0.16, 2.3, 0.16], BEAM);
    }
    block(v, [0., 1., -d + 0.16], [1.44, 2., 0.18], BEAM);
    block(v, [0., 1., -d + 0.04], [1.12, 1.86, 0.12], m);
    block(v, [0., 1.52, -d - 0.06], [0.49, 0.33, 0.08], LAMP);
    roof(v, [0., 2.33, -d], 0.8, 0.55, 0.41, m);
    for i in 0..4 {
        let u = i as f32;
        block(
            v,
            [0., -0.15 - u * 0.18, -d - 0.27 - u * 0.27],
            [2.25, 0.28, 0.37],
            STONE_MAT,
        );
    }
    if matches!(k, HALL | PALACE | SCHOOL) {
        block(v, [0., h + pitch, 0.45], [1.72, 1.92, 1.67], accent);
        block(v, [0., h + pitch + 0.43, 0.45], [1.75, 0.53, 1.71], GLASS);
        roof(v, [0., h + pitch + 0.98, 0.45], 0.94, 0.94, 0.86, m);
        banner(v, [0., h + pitch + 1.9, 0.45], 1.35, accent, t);
    } else if k == MARKET {
        for i in -3..=3 {
            block(
                v,
                [i as f32 * 0.8, 2.48, -d - 0.32],
                [0.81, 0.31, 1.26],
                if i % 2 == 0 { CHALK } else { accent },
            );
        }
    } else if k == HOSPITAL {
        block(v, [0., 3.56, -d], [1.52, 0.44, 0.18], 14.);
        block(v, [0., 3.56, -d], [0.44, 1.52, 0.18], 14.);
    } else {
        for j in 0..if k == FACTORY { 3 } else { 1 } {
            let x = w * 0.61;
            let z = d * 0.57 - j as f32 * 1.27;
            block(v, [x, h, z], [0.68, pitch * 2. + 1., 0.68], STONE_MAT);
            block(v, [x, h + pitch + 0.58, z], [0.9, 0.2, 0.9], BEAM);
        }
    }
}
fn road(v: &mut Mesh, l: Lot) {
    let [w, d] = l.size();
    let n = (d * 4.) as i32;
    for i in 0..n {
        let z = -d + 0.25 + i as f32 * 0.5;
        let h = l.deck_at(shifted(l.at, l.angle(), 0., z)) - l.y;
        block(
            v,
            [0., h - 0.11, z],
            [2. * w, 0.22, 0.485],
            if l.kind == ROAD {
                STONE_MAT
            } else if i % 3 == 0 {
                2.
            } else {
                BEAM
            },
        );
        for s in [-1., 1.] {
            if matches!(l.kind, BRIDGE | DOCK) && i % 4 == 0 {
                block(v, [s * (w - 0.1), h - 2., z], [0.2, 6., 0.2], BEAM);
                block(v, [s * (w - 0.1), h + 1., z], [0.27, 0.19, 0.27], BRASS);
                block(
                    v,
                    [s * (w - 0.1), h + 0.75, z + 0.74],
                    [0.12, 0.11, 2.05],
                    2.,
                );
            }
            if l.kind == TUNNEL {
                block(
                    v,
                    [s * (w - 0.33), h + 0.85, z],
                    [0.68, 3.45, 0.5],
                    STONE_MAT,
                );
                block(
                    v,
                    [s * (w - 0.64), h + 2.64, z],
                    [1.21, 0.55, 0.5],
                    STONE_MAT,
                );
                block(v, [0., h + 3., z], [2.32, 0.49, 0.5], STONE_MAT);
            }
        }
    }
}
fn special(v: &mut Mesh, l: Lot, t: f32, near: bool) {
    let [w, d] = l.size();
    let accent = CLOTH[l.style];
    let m = TILE[l.style];
    match l.kind {
        FARM => {
            block(v, [0., 0., 0.], [w * 2., 0.16, d * 2.], BEAM);
            for i in -3..=3 {
                let x = i as f32;
                block(v, [x, 0.15, 0.], [0.68, 0.24, d * 1.78], 2.);
                if near {
                    for j in -4..=4 {
                        let z = j as f32 * 0.74;
                        let h = 0.68 + 0.18 * (x + z).cos() + 0.1 * l.level as f32;
                        solid(
                            v,
                            5,
                            if i % 2 == 0 { 1. } else { PINE },
                            &[
                                [x, 0.25, z, 0.21],
                                [x, h, z, 0.44],
                                [x + 0.1, h + 0.16, z, 0.],
                            ],
                        );
                        solid(v, 4, BRASS, &[[x, h, z, 0.15], [x, h + 0.33, z, 0.]]);
                    }
                }
            }
            for s in [-1., 1.] {
                block(v, [s * w, 0.7, 0.], [0.16, 0.13, d * 2.], 2.);
                for i in -2..=2 {
                    block(v, [s * w, 0.51, i as f32 * 2.], [0.17, 1.02, 0.17], BEAM);
                }
            }
        }
        MILL => {
            let h = 5.6 + l.level as f32 * 0.55;
            solid(v, 10, CHALK, &[[0., 0., 0., 2.34], [0., h, 0., 1.45]]);
            solid(
                v,
                10,
                m,
                &[
                    [0., h - 0.36, 0., 2.01],
                    [0., h, 0., 2.13],
                    [0., h + 2., 0., 0.],
                ],
            );
            block(v, [0., 0.93, -1.92], [1.18, 1.86, 0.19], BEAM);
            let blade = |r: f32, b: f32, a: f32| {
                [
                    r * a.cos() - b * a.sin(),
                    h - 0.88 + r * a.sin() + b * a.cos(),
                    -2.31,
                ]
            };
            for i in 0..4 {
                let a = t * 0.71 + i as f32 * TAU * 0.25;
                let p = |r, b| blade(r, b, a);
                quad(
                    v,
                    p(0., -0.08),
                    p(4.7, -0.08),
                    p(4.7, 0.08),
                    p(0., 0.08),
                    BEAM,
                );
                quad(
                    v,
                    p(0.91, 0.),
                    p(4.55, 0.),
                    p(4.55, 0.84),
                    p(1.43, 0.61),
                    CHALK,
                );
                quad(
                    v,
                    p(4., 0.),
                    p(4.55, 0.),
                    p(4.55, 0.87),
                    p(4., 0.84),
                    accent,
                );
            }
            block(v, [0., h - 0.88, -2.43], [0.56, 0.59, 0.64], BRASS);
        }
        TENT => {
            roof(v, [0., 0.21, 0.], 1.74, 1.85, 2.21, accent);
            triangle(
                v,
                [-0.83, 0., -1.87],
                [0., 2.35, -1.87],
                [0.83, 0., -1.87],
                SHADOW,
            );
        }
        FIRE => {
            for i in 0..8 {
                let (s, c) = (i as f32 * TAU / 8.).sin_cos();
                block(v, [s * 0.76, 0.16, c * 0.76], [0.47, 0.32, 0.41], STONE_MAT);
                solid(
                    v,
                    5,
                    if i % 2 == 0 { 9. } else { 10. },
                    &[
                        [s * 0.34, 0.15, c * 0.34, 0.28],
                        [s * 0.21, 0.96 + 0.33 * (t * 9. + s).sin(), c * 0.2, 0.],
                    ],
                );
            }
        }
        SPIRE | PORT => {
            let h = if l.kind == PORT { 12. } else { 7. };
            solid(
                v,
                8,
                m,
                &[
                    [0., 0., 0., 1.95],
                    [0., h * 0.75, 0., 0.72],
                    [0., h, 0., 0.],
                ],
            );
            for i in 1..4 {
                let y = h * 0.2 * i as f32;
                solid(v, 12, 5., &[[0., y, 0., 2.13], [0., y + 0.21, 0., 2.13]]);
            }
            if l.kind == PORT {
                for s in [-1., 1.] {
                    block(v, [s * 3.3, 3., 0.], [1.13, 6., 1.13], GLASS);
                    block(v, [s * 3.3, 6.1, 0.], [1.2, 0.33, 1.2], LAMP);
                }
            }
        }
        _ => residence(v, l, t, near),
    }
}
fn structure(v: &mut Mesh, l: Lot, t: f32, near: bool, ghost: Option<bool>) {
    let [w, d] = l.size();
    let start = v.len();
    if ghost.is_none() {
        if l.route() {
            road(v, l)
        } else {
            block(v, [0., -2.55, 0.], [2. * w, 5., 2. * d], STONE_MAT);
            block(v, [0., -0.13, 0.], [2. * w + 0.19, 0.29, 2. * d + 0.19], 2.);
            special(v, l, t, near);
        }
    }
    if let Some(valid) = ghost {
        let line = if valid { 5. } else { 22. };
        // Leave a sparse wire-like silhouette with dashed edges and uprights.

        for s in [-1., 1.] {
            for i in 0..12 {
                let k = i as f32 / 6. - 0.93;
                block(v, [s * w, 0.18, d * k], [0.15, 0.15, d * 0.12], line);
                block(v, [w * k, 0.18, s * d], [w * 0.12, 0.15, 0.15], line);
            }
            for u in [-1., 1.] {
                block(v, [s * w, 0.65, u * d], [0.13, 1.47, 0.13], line);
                block(v, [s * w, 1.4, u * d], [0.38, 0.21, 0.38], line);
            }
        }
        block(v, [0., 0.19, -d], [1.6, 0.38, 0.46], BRASS);
        block(v, [0., 0.18, 0.], [w * 1.88, 0.11, 0.09], line);
        block(v, [0., 0.18, 0.], [0.09, 0.11, d * 1.88], line);
        // Miniature for orientation. The footprint stays full scale.
        let kit = v.len();
        if l.route() {
            road(v, l)
        } else {
            special(v, l, t, true)
        }
        for p in &mut v[kit..] {
            p[0] *= 0.68;
            p[1] = 0.42 + p[1] * 0.68;
            p[2] *= 0.68;
        }
    } else if l.progress < 1. {
        let h = 0.08 + 0.92 * l.progress;
        for p in &mut v[start..] {
            if p[1] > 0. {
                p[1] *= h;
            }
        }
        for s in [-1., 1.] {
            for a in [-1., 1.] {
                block(v, [s * w, 2.4, a * d], [0.14, 4.8, 0.14], BEAM);
            }
            for n in 1..=3 {
                block(v, [s * w, n as f32 * 1.4, 0.], [0.17, 0.15, d * 2.], BRASS);
            }
        }
    }
    transform(&mut v[start..], l);
}
fn person(v: &mut Mesh, p: Pos, y: f32, angle: f32, walk: f32, coat: f32) {
    let first = v.len();
    // A small contact patch under the boots at ground level.
    if (floor(p) - y).abs() < 0.12 {
        solid(v, 10, SHADOW, &[[0., 0.035, 0., 0.42], [0., 0.049, 0., 0.]]);
    }
    for s in [-1., 1.] {
        block(
            v,
            [s * 0.14, 0.37, s * walk * 0.18],
            [0.21, 0.71, 0.24],
            SHADOW,
        );
        block(
            v,
            [s * 0.14, 0.11, s * walk * 0.24 + 0.04],
            [0.23, 0.22, 0.37],
            BEAM,
        );
        block(
            v,
            [s * 0.34, 1.04, -s * walk * 0.17],
            [0.17, 0.52, 0.21],
            coat,
        );
        block(
            v,
            [s * 0.34, 0.79, -s * walk * 0.18],
            [0.18, 0.22, 0.2],
            BRASS,
        );
    }
    block(v, [0., 1., 0.], [0.54, 0.72, 0.39], coat);
    block(v, [0., 1.03, -0.24], [0.47, 0.51, 0.23], BEAM);
    block(v, [0., 1.17, -0.36], [0.47, 0.08, 0.035], BRASS);
    block(v, [0., 1.35, 0.], [0.59, 0.13, 0.44], BRASS);
    solid(
        v,
        9,
        CHALK,
        &[
            [0., 1.35, 0., 0.24],
            [0., 1.64, 0., 0.34],
            [0., 1.82, 0., 0.22],
            [0., 1.89, 0., 0.],
        ],
    );
    block(v, [0., 1.58, 0.22], [0.48, 0.24, 0.19], GLASS);
    block(v, [0., 1.63, 0.319], [0.32, 0.04, 0.016], 5.);
    let (s, c) = angle.sin_cos();
    for a in &mut v[first..] {
        let [x, h, z, u, n, w, _] = *a;
        a[0] = p[0] + x * c + z * s;
        a[1] = y + h;
        a[2] = p[1] + z * c - x * s;
        a[3] = u * c + w * s;
        a[4] = n;
        a[5] = w * c - u * s;
    }
}
fn landmark(v: &mut Mesh, t: Target, time: f32, claimed: bool) {
    let [x, z] = t.at;
    let h = floor(t.at);
    match t.kind {
        HERD => {
            grazer(v, t.at, time, 0., true);
            grazer(v, t.at, time, 3., true);
        }
        CAVE => {
            // A hollow vault with an open mouth and a crystal seam.
            for i in 0..10 {
                let (s, c) = (i as f32 * TAU / 18.).sin_cos();
                let a = x + c * 2.53;
                let y = h + s * 2.79;
                solid(
                    v,
                    7,
                    STONE_MAT,
                    &[
                        [a, y - 1.91, z, 1.68],
                        [a, y, z, 1.99],
                        [a, y + 1.64, z, 0.61],
                    ],
                );
            }
            block(v, [x, h + 1., z + 2.42], [5.5, 4.5, 0.88], SHADOW);
            if !claimed {
                for a in [-0.91, 0., 1.] {
                    landmarks::shard(v, [x + a, h, z + 0.88], 0.38, 5.);
                }
            }
        }
        RUIN => {
            for i in [-1., 1.] {
                for j in [-1., 1.] {
                    let y = if i == j { 3.8 } else { 1.53 };
                    block(
                        v,
                        [x + i * 2., h + y * 0.5 - 0.44, z + j * 2.],
                        [0.84, y + 0.88, 0.84],
                        STONE_MAT,
                    );
                    block(
                        v,
                        [x + i * 2., h + y, z + j * 2.],
                        [1.32, 0.27, 1.32],
                        BRASS,
                    );
                }
            }
            if !claimed {
                landmarks::shard(v, [x, h, z], 0.77, 14.);
            }
        }
        EMPTY => {
            for s in [-1., 1.] {
                let a = x + s * 3.3;
                let y = floor([a, z]);
                block(v, [a, y, z], [4., 1.66, 4.], STONE_MAT);
                for u in [-1., 1.] {
                    block(v, [a + u * 1.71, y + 1.46, z], [0.29, 3.7, 0.31], BEAM);
                }
                if s > 0. {
                    roof(v, [a, y + 3.08, z], 2., 1.97, 1., 6.);
                }
            }
        }
        _ => {
            block(v, [x, h + 0.41, z], [1.39, 0.89, 1.01], BEAM);
            block(
                v,
                [x, h + 0.69, z],
                [1.43, 0.14, 1.05],
                if claimed { STONE_MAT } else { LAMP },
            );
        }
    }
}
pub(super) fn draw(v: &mut Mesh, eye: Pos, alt: f32) {
    game::read(|g| {
        if !g.active {
            return;
        }
        let time = g.tick;
        for &t in &g.sites {
            if dist(t.at, eye) < 190. && alt < 200. {
                landmark(v, t, time, g.known & (1 << t.kind) != 0);
            }
        }
        let mut id = 0;
        for &l in &g.lots {
            let distance = dist(l.at, eye).hypot(alt);
            if distance > 740. {
                continue;
            }
            if distance > 130. {
                let [w, d] = l.extent();
                if !l.route() {
                    block(v, [l.at[0], l.y + 1., l.at[1]], [w * 2., 2., d * 2.], CHALK);
                    block(
                        v,
                        [l.at[0], l.y + 2.35, l.at[1]],
                        [w * 2.2, 0.9, d * 2.2],
                        TILE[l.style],
                    );
                }
                continue;
            }
            structure(v, l, time, distance < 95., None);
            let n = l.workers + if l.kind == HALL { g.free() } else { 0 };
            for i in 0..n {
                let a = TAU * i as f32 / n as f32 + time * 0.51;
                let r = l.size()[0].max(l.size()[1]) + 1.12;
                let p = shifted(l.at, a, 0., r);
                if !water(p) {
                    person(
                        v,
                        p,
                        g.deck(p).unwrap_or_else(|| floor(p)),
                        a + TAU * 0.25,
                        (time * 8. + a).sin(),
                        CLOTH[id % 3],
                    );
                }
                id += 1;
            }
        }
        if let Some(l) = g.preview {
            structure(v, l, time, true, Some(g.reason == 0));
        }
        if g.walking && (g.chase > 1.6 || g.preview.is_some()) {
            let p = g.feet;
            let y = g.deck(p).unwrap_or_else(|| floor(p)) + g.jump - if g.wet { 1.06 } else { 0. };
            person(v, p, y, g.heading, g.stride.sin(), CLOTH[g.crest]);
        }
        if let Some(t) = g.scan {
            let [x, z] = t.at;
            let y = floor(t.at);
            let h = y + 3.4 + 0.27 * (time * 3.).sin();
            block(v, [x, y + 1.47, z], [0.055, 3., 0.055], 5.);
            solid(
                v,
                5,
                5.,
                &[[x, h - 0.6, z, 0.], [x, h, z, 0.36], [x, h + 0.54, z, 0.]],
            );
        }
        if g.flash > 0. {
            let [x, z] = g.burst.at;
            let r = 0.8 - g.flash;
            let h = floor([x, z]) + 0.6 + r * 2.4;
            for i in 0..12 {
                let (s, c) = (i as f32 * TAU / 12.).sin_cos();
                block(
                    v,
                    [x + s * r, h + s * 0.35, z + c * r],
                    [0.12; 3],
                    if i % 2 == 0 { 5. } else { BRASS },
                );
            }
        }
    })
}
