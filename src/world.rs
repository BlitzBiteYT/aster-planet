fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
fn hash(mut x: u32) -> f32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846ca68b);
    (x ^ (x >> 16)) as f32 / 2147483648. - 1.
}
fn noise(p: [f32; 3], k: f32, seed: u32) -> f32 {
    let v = p.map(|a| a * k);
    let [x, y, z] = v.map(|a| a.floor() as i32 as u32);
    let [u, v, w] = v.map(|a| {
        let b = a - a.floor();
        b * b * (3. - 2. * b)
    });
    let at = |i: u32, j: u32| {
        let n = x
            .wrapping_add((y.wrapping_add(i)).wrapping_mul(7919))
            .wrapping_add((z.wrapping_add(j)).wrapping_mul(104729))
            .wrapping_add(seed);
        mix(hash(n), hash(n.wrapping_add(1)), u)
    };
    mix(mix(at(0, 0), at(1, 0), v), mix(at(0, 1), at(1, 1), v), w)
}
fn fbm(p: [f32; 3], mut k: f32, s: u32, n: u32) -> f32 {
    let (mut f, mut a) = (0., 1.);
    for i in 0..n {
        f += a * noise(p, k, s.wrapping_add(i * 131));
        k *= 2.07;
        a *= 0.56;
    }
    f
}
fn height(p: [f32; 3], s: u32) -> f32 {
    let warp = noise(p, 4., s ^ 37) * 0.14;
    let q = p.map(|x| x + warp);
    fbm(q, 2.8, s, 9) + 0.29 * (0.5 - fbm(q, 14., s ^ 123, 6).abs()) - 0.18
}
pub fn bake(w: usize, h: usize, seed: u32) -> Vec<u8> {
    let mut out = Vec::with_capacity(w * h * 4);
    for j in 0..h {
        let (y, r) = (((j as f32 + 0.5) / h as f32 - 0.5) * std::f32::consts::PI).sin_cos();
        let mut last = 0.;
        for i in 0..=w {
            let (x, z) = (((i as f32 - 0.5) / w as f32 - 0.5) * std::f32::consts::TAU).sin_cos();
            let p = [r * x, y, r * z];
            let e = height(p, seed);
            let slope = (last - e) * 5.;
            last = e;
            if i == 0 {
                continue;
            }
            let wet = fbm(p, 6., seed ^ 57, 5);
            let ice = ((y.abs() + 0.07 * wet - 0.84) * 16.).clamp(0., 1.);
            let color = if e < 0. {
                let t = (1. + e * 3.8).max(0.).powi(3);
                [5. + 23. * t, 35. + 133. * t, 75. + 104. * t]
            } else {
                let sand = (1. - e * 27.).max(0.);
                let dry = (0.7 - wet * 0.65 - (y.abs() - 0.32).abs() * 2.).clamp(0., 1.);
                let rock = ((e - 0.32) * 2.).clamp(0., 1.);
                let snow = ((e + 0.24 * wet - 0.77) * 6.).clamp(0., 1.);
                let shade = (1. + slope).clamp(0.45, 1.65);
                std::array::from_fn(|i| {
                    let grass = mix([34., 88., 61.][i], [196., 151., 91.][i], dry);
                    let land = mix(grass, [127., 114., 98.][i], rock);
                    mix(mix(land, 231., snow), [211., 191., 132.][i], sand) * shade
                })
            };
            let swirl = fbm(p, 4., seed ^ 99, 4);
            let cloud = fbm(
                [p[0] + 0.14 * swirl, y * 1.9 + 0.1 * swirl, p[2]],
                9.,
                seed ^ 71,
                7,
            );
            for c in color {
                out.push(mix(c, 222. + wet * 25., ice) as u8)
            }
            out.push(((cloud - 0.16) * 265.) as u8);
        }
    }
    out
}
