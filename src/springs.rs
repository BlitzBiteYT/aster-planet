// Closed rings define each falling sheet. A separate annulus and a hollow
// crown of spray meet the excavated pool at sea level, even in the mirror.
use super::{Island, Packed, TAU};

fn strip<const N: usize>(out: &mut Vec<Packed>, a: &[Packed; N], b: &[Packed; N]) {
    for i in 0..N {
        let j = (i + 1) % N;
        out.extend([a[i], b[i], a[j], a[j], b[i], b[j]]);
    }
}

pub(super) fn waterfall(out: &mut Vec<Packed>, island: &Island, [x, z]: [f32; 2], wide: bool) {
    let [east, up, north] = island.center;
    let radius = island.radius;
    let mouth = if wide { 9.6 } else { 7.8 };
    let ring = |level: usize| -> [Packed; 12] {
        let t = level as f32 / 21.;
        let bend = 1. - (1. - (t * 4.5).min(1.)).powi(3);
        let drop = up + radius * 0.26;
        let h = radius * 0.26 - (drop + 1.) * t * (0.26 + 0.74 * t);
        let cx = x - east - 7. * (1. - bend) + 1.7 * (TAU * t).sin();
        let cz = z - north + radius * 0.48 * (1. - bend);
        let width = mouth * (1.05 - 0.27 * t + 0.37 * t.powi(9));
        std::array::from_fn(|i| {
            let a = TAU * i as f32 / 12.;
            let (s, c) = a.sin_cos();
            let r = width * (1. + 0.096 * (3. * a + 14. * t).sin());
            [
                cx + c * r,
                h,
                cz + s * r * 0.52,
                c,
                t,
                (i % 4) as f32 / 3.,
                5.,
                east,
                up,
                north,
            ]
        })
    };
    let mut last = ring(0);
    for i in 1..=21 {
        let next = ring(i);
        strip(out, &last, &next);
        last = next;
    }
}

pub(super) fn splash(out: &mut Vec<Packed>, [east, north]: [f32; 2], size: f32) {
    let ring = |r: f32, y: f32, fade: f32, kind: f32| -> [Packed; 28] {
        std::array::from_fn(|i| {
            let a = TAU * i as f32 / 28.;
            let (s, c) = a.sin_cos();
            let v = 0.5 + 0.29 * (a * 6.).sin() + 0.19 * (a * 11.).cos();
            let length = size * r * (0.91 + 0.21 * v);
            [
                c * length,
                y * (0.7 + v * 0.64) * size,
                s * length,
                a,
                fade,
                v,
                kind,
                east,
                0.,
                north,
            ]
        })
    };
    let inner = ring(2., 0.44, 0., 6.);
    let edge = ring(15., 0.27, 0.35, 6.);
    let outer = ring(41., 0.14, 1., 6.);
    strip(out, &inner, &edge);
    strip(out, &edge, &outer);
    let lip = ring(6., 0.08, 0., 7.);
    let mid = ring(15., 6.6, 0.32, 7.);
    let plume = ring(29., 16., 1., 7.);
    strip(out, &lip, &mid);
    strip(out, &mid, &plume);
}
