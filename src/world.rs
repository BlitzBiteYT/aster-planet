#[path = "drainage.rs"]
pub mod drainage;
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
    world_map(w, h, seed, 0., 1.)
}
pub fn world_map(w: usize, h: usize, seed: u32, sea: f32, terrain: f32) -> Vec<u8> {
    let mut out = Vec::with_capacity(w * h * 4);
    for j in 0..h {
        let (y, r) = (((j as f32 + 0.5) / h as f32 - 0.5) * std::f32::consts::PI).sin_cos();
        let mut last = 0.;
        for i in 0..=w {
            let (x, z) = (((i as f32 - 0.5) / w as f32 - 0.5) * std::f32::consts::TAU).sin_cos();
            let p = [r * x, y, r * z];
            let e = height(p, seed) * terrain + sea;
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

/// RG8. Sea level at 128, moisture in green.
pub fn relief(w: usize, h: usize, seed: u32) -> Vec<u8> {
    world_relief(w, h, seed, 0., 1.)
}
pub fn world_relief(w: usize, h: usize, seed: u32, sea: f32, terrain: f32) -> Vec<u8> {
    let mut data = Vec::with_capacity(w * h * 2);
    for j in 0..h {
        let (y, r) = (((j as f32 + 0.5) / h as f32 - 0.5) * std::f32::consts::PI).sin_cos();
        for i in 0..w {
            let (x, z) = (((i as f32 + 0.5) / w as f32 - 0.5) * std::f32::consts::TAU).sin_cos();
            let p = [x * r, y, z * r];
            data.push((128. + (height(p, seed) * terrain + sea) * 110.).round() as u8);
            data.push((128. + fbm(p, 6., seed ^ 57, 5) * 80.).round() as u8);
        }
    }
    data
}

// Wrap lattice indices before interpolation so both edges share gradients.
fn tile(x: f32, y: f32, n: i32, seed: u32) -> f32 {
    let (x, y) = (x * n as f32, y * n as f32);
    let sample = |i, j| {
        let a = (x.floor() as i32 + i as i32).rem_euclid(n);
        let b = (y.floor() as i32 + j as i32).rem_euclid(n);
        hash((a + b * 7919) as u32 + seed)
    };
    let ease = |t: f32| {
        let f = t - t.floor();
        f * f * (3. - 2. * f)
    };
    mix(
        mix(sample(0, 0), sample(1, 0), ease(x)),
        mix(sample(0, 1), sample(1, 1), ease(x)),
        ease(y),
    )
}
pub fn ridge(x: f32, y: f32) -> [u8; 2] {
    let (x, y) = (x.rem_euclid(1.), y.rem_euclid(1.));
    let a = x + 0.06 * tile(x, y, 4, 12) + 0.014 * tile(x, y, 17, 21);
    let b = y + 0.06 * tile(x, y, 5, 34) + 0.014 * tile(x, y, 15, 76);
    let (mut sum, mut weight, mut amp) = (0., 1., 0.48);
    for i in 0..6 {
        let r = 1. - tile(a, b, 8 << i, 234 + i * 139).abs();
        let v = r * r * weight;
        sum += v * amp;
        weight = (v * 1.65 + 0.12).min(1.);
        amp *= 0.56;
    }
    [
        (sum * 255.) as u8,
        (128. + tile(a, b, 31, 2345) * 86. + tile(x, y, 111, 457) * 39.) as u8,
    ]
}

// Local metres east and north of the default landing. Broad shields support
// sharper volcanic spires. Warping before the distance test breaks radial symmetry.
pub fn island(x: f32, z: f32, seed: u32) -> f32 {
    let p = [x * 0.001, z * 0.001, 0.27];
    let rough = fbm(p, 1.85, seed ^ 208, 6);
    let fold = fbm(p, 3.6, seed ^ 842, 5);
    let u = x + 125. * fbm(p, 1.2, seed ^ 10, 4);
    let v = z + 125. * fbm(p, 1.1, seed ^ 20, 4);
    let shield = |cx: f32, cy: f32, sx: f32, sy: f32, top: f32| {
        let d = ((u - cx) / sx).hypot((v - cy) / sy);
        top * (1. - d) + rough * 42.
    };
    let spire = |cx: f32, cy: f32, width: f32, top: f32| {
        let dx = u - cx;
        let dz = v - cy;
        let d = dx.hypot(dz);
        let a = dz.atan2(dx);
        let rib = 1. + 0.09 * (a * 5. + rough).cos() + 0.065 * (a * 9. + fold).cos();
        let s = (1. - d * rib / width).max(0.);
        top * s.powf(1.52)
    };
    let mut land = -175_f32;
    for (a, b, c, d, h) in [
        (-40., 2950., 2520., 1600., 388.),
        (-1740., 2560., 900., 900., 186.),
        (1410., 2610., 1290., 780., 195.),
        (-5580., 4180., 1520., 1550., 389.),
        (5980., 3860., 1620., 1820., 389.),
        (4800., -980., 1810., 2170., 330.),
        (-4350., -1650., 2480., 1790., 384.),
        (-4180., -3710., 1520., 1550., 276.),
        (-2570., -2610., 1110., 1950., 279.),
        (-3630., -970., 1500., 1460., 340.),
        (450., -3200., 2180., 2650., 371.),
        (740., 6550., 1770., 1180., 301.),
        (-2140., -5990., 1580., 1160., 261.),
        (3850., -5150., 2100., 1600., 390.),
    ] {
        land = land.max(shield(a, b, c, d, h));
    }
    let mut peak = 0_f32;
    for (a, b, w, h) in [
        (-150., 2800., 1300., 970.),
        (-910., 2670., 820., 550.),
        (540., 3050., 1120., 590.),
        (1250., 2740., 680., 245.),
        (-5620., 3960., 1390., 1020.),
        (-4910., 3800., 1040., 640.),
        (5990., 3810., 1390., 1360.),
        (5200., -1030., 1140., 800.),
        (-4590., -1460., 1790., 1110.),
        (-3980., -2290., 960., 465.),
        (-3290., -1040., 1390., 680.),
        (-2840., -2320., 980., 365.),
        (-1810., -1890., 1200., 600.),
        (90., -3650., 1810., 1200.),
        (1000., -2970., 1120., 850.),
        (870., 6560., 1310., 780.),
        (4400., -5620., 1040., 600.),
    ] {
        if (u - a as f32).abs() < w * 1.3 && (v - b as f32).abs() < w * 1.3 {
            peak = peak.max(spire(a, b, w, h));
        }
    }
    let k = (land / 155.).clamp(0., 1.);
    let h = land + peak + (rough * 78. + fold * 28. - fold.abs() * 35.) * k;
    // Sheltered, connected pools inside the western caldera.
    let lake = |cx, cz, rx, rz| {
        let dx: f32 = (u - cx) / rx;
        let dz: f32 = (v - cz) / rz;
        (dx.hypot(dz) - 1.) * 234. + rough * 57. + fold * 15.
    };
    let h = h
        .min(lake(-3560., -3080., 365., 504.))
        .min(lake(-3190., -2360., 172., 310.));
    // Carve an ice basin and furnace, and terrace the dry southern massif.
    let basin = |cx, cz, rx, rz| {
        let a: f32 = (x - cx) / rx;
        let b: f32 = (z - cz) / rz;
        ((a.hypot(b) - 1.) + rough * 0.1) * 435.
    };
    let mut h = h;
    // Feather the excavation back into the mountain without a square cutoff.
    for (cx, cz, rx, rz, depth) in [
        (5660., 3320., 480., 320., 0.14),
        (4920., -1050., 560., 445., 0.52),
    ] {
        let t = ((1650. - (x - cx).hypot(z - cz)) / 850.).clamp(0., 1.);
        if t > 0. {
            h = mix(
                h,
                h.min(basin(cx, cz, rx, rz) * depth),
                t * t * (3. - 2. * t),
            );
        }
    }
    // Serrated alpine ridge beyond the frozen lake.
    for (cx, cz, r, top) in [
        (5100., 4070., 550., 330.),
        (5600., 4140., 490., 450.),
        (5920., 4040., 380., 250.),
        (6400., 4140., 510., 410.),
    ] {
        let t = (1. - (x - cx).hypot(z - cz) / r).max(0.);
        h += t * (top + rough * 62. + fold * 54.);
    }
    let woodland = ((930. - (x + 5400.).hypot(z - 2940.)) / 520.).clamp(0., 1.);
    h = mix(
        h,
        96. + rough * 14. + fold * 4.,
        woodland * woodland * (3. - 2. * woodland),
    );
    // Broad sand floor and three wind-cut sandstone towers.
    let valley = ((1260. - (x - 700.).hypot(z + 4410.)) / 670.).clamp(0., 1.);
    let plateau = ((1950. - (x - 630.).hypot(z + 3960.)) / 780.).clamp(0., 1.);
    h = mix(
        h,
        110. + (h - 110.) * 0.26,
        plateau * plateau * (3. - 2. * plateau),
    );
    let mut floor = 112. + rough * 8. + fold * 3.;
    for (cx, cz, r, top) in [
        (560., -4200., 83., 139.),
        (700., -4040., 112., 190.),
        (970., -4140., 135., 117.),
    ] {
        let d = (x - cx).hypot(z - cz) + rough * 21. + fold * 9.;
        floor += top * ((r - d) / (r * 0.36)).clamp(0., 1.);
    }
    h = mix(h, floor, valley * valley * (3. - 2. * valley));
    let dry = ((1940. - (x - 400.).hypot(z + 3440.)) / 550.).clamp(0., 1.);
    if dry > 0. && h > 15. {
        let t = (h - 15.) / 90.;
        let step = ((t.fract() - 0.58) * 4.).clamp(0., 1.);
        h = mix(
            h,
            15. + 90. * (t.floor() + step * step * (3. - 2. * step)),
            dry * 0.86,
        );
    }
    // Low rolling savanna, with the eastern ridge left standing.
    let plain = ((1450. - (x - 3410.).hypot(z + 4960.)) / 680.).clamp(0., 1.);
    let h = mix(
        h,
        45. + rough * 7. + fold * 2.,
        plain * plain * (3. - 2. * plain),
    );
    // A sheltered strand, curving around the point where the camera first lands.
    let strand = 0.080 * (6.7 - z - 0.33 * x + 0.003 * x * x);
    let shore = strand + rough * 2. * ((x.abs() + z.abs()) / 120.).min(1.);
    let blend = ((x.hypot(z) - 110.) / 550.).clamp(0., 1.);
    mix(shore, h, blend * blend * (3. - 2. * blend)).max(-192.)
}
pub fn archipelago(size: usize, seed: u32) -> Vec<u8> {
    let channel = drainage::route(|x, z| island(x, z, seed));
    with_channel(size, seed, &channel)
}

pub fn with_channel(size: usize, seed: u32, channel: &drainage::Route) -> Vec<u8> {
    let step = 20000. / size as f32;
    let mut heights = Vec::with_capacity(size * size);
    for y in 0..size {
        let z = (y as f32 + 0.5) * step - 10000.;
        let section = drainage::sample(z, |j| channel[j]);
        for x in 0..size {
            let x = (x as f32 + 0.5) * step - 10000.;
            let mut h = island(x, z, seed);
            if (1280. ..2820.).contains(&z) && (0. ..1760.).contains(&x) {
                h = drainage::carve(x, z, h, section);
            }
            // A shallow plunge pool under each spring connects to the lagoon.
            if (500. ..1400.).contains(&z) {
                for [east, north] in drainage::PLUNGE {
                    let t = ((85. - (x - east).hypot(z - north)) / 44.).clamp(0., 1.);
                    h = mix(h, -6., t * t * (3. - 2. * t));
                }
            }
            heights.push(h);
        }
    }
    encode_heights(size, step, heights)
}

fn encode_heights(size: usize, step: f32, heights: Vec<f32>) -> Vec<u8> {
    let mut out = Vec::with_capacity(size * size * 4);
    for j in 0..size {
        for i in 0..size {
            let idx = j * size + i;
            let slope = |a: usize, b: usize| {
                (128. + ((heights[a] - heights[b]) / (2. * step)).atan() * 80.) as u8
            };
            let h = ((heights[idx] + 256.) * 24.).round() as u16;
            out.extend([
                (h >> 8) as u8,
                h as u8,
                slope(idx - usize::from(i > 0), idx + usize::from(i + 1 < size)),
                slope(
                    idx - size * usize::from(j > 0),
                    idx + size * usize::from(j + 1 < size),
                ),
            ]);
        }
    }
    out
}

// Local microclimates, sampled by the terrain, map and streamed vegetation.
// Red = temperature, green = aridity, blue = geothermal activity.
pub fn climate(size: usize, seed: u32) -> Vec<u8> {
    let mut out = Vec::with_capacity(size * size * 4);
    for j in 0..size {
        for i in 0..size {
            let metre = |k: usize| ((k as f32 + 0.5) / size as f32 - 0.5) * 20000.;
            let (x, z) = (metre(i), metre(j));
            let border = fbm([x / 1100., z / 1100., 0.4], 1., seed ^ 93, 4) * 185.;
            let mut field = [0.64, 0.32, 0.];
            for (cx, cz, radius, target) in [
                (0., 0., 1100., [0.98, 0.12, 0.]),
                (-5500., 4150., 2050., [0.36, 0.16, 0.]),
                (3880., -5200., 2250., [0.9, 0.62, 0.]),
                (400., -3400., 2160., [0.97, 0.97, 0.]),
                (5850., 3810., 2160., [0.04, 0.22, 0.]),
                (4900., -900., 2010., [0.74, 0.38, 1.]),
            ] {
                let t = ((radius + border - (x - cx).hypot(z - cz)) / 650.).clamp(0., 1.);
                for k in 0..3 {
                    field[k] = mix(field[k], target[k], t * t * (3. - 2. * t));
                }
            }
            out.extend(field.map(|v| (v * 255.).round() as u8));
            out.push(255);
        }
    }
    out
}

// Periodic cloud density and a sun-facing edge sample for the cloud sheet.
pub fn clouds(seed: u32) -> Vec<u8> {
    let mut data = Vec::with_capacity(512 * 512 * 2);
    let density = |x: f32, y: f32| {
        let mut sum = 0.;
        for i in 0..6 {
            sum +=
                tile(x, y, 5 << i, seed.wrapping_add(i * 173) % 100000) * 0.54_f32.powi(i as i32);
        }
        (128. + sum * 105.).clamp(0., 255.) as u8
    };
    for j in 0..512 {
        for i in 0..512 {
            let (x, y) = (i as f32 / 512., j as f32 / 512.);
            data.extend([density(x, y), density(x - 0.017, y + 0.013)]);
        }
    }
    data
}

// Foreign landing recipe v1. A windswept promontory faces a broken ring
// of peaks. Preserve an open arrival pad even on the steepest worlds.
pub(crate) fn landing(seed: u32, cancel: &impl Fn() -> bool) -> Option<Vec<u8>> {
    let step = 20000. / 512.;
    let mut heights = Vec::with_capacity(512 * 512);
    let peaks: Vec<_> = (0u32..13)
        .map(|i| {
            let n = |k: u32| hash(seed ^ (i * 17 + k));
            let a = i as f32 * 0.483 + n(1) * 0.16;
            let (s, c) = a.sin_cos();
            let r = 3600. + n(2) * 1750.;
            (r * s, r * c, 1450. + n(3) * 850., 760. + n(4) * 610.)
        })
        .collect();
    let warp = 0.6 + 0.34 * hash(seed ^ 74);
    for j in 0..512 {
        if j % 16 == 0 && cancel() {
            return None;
        }
        for i in 0..512 {
            let x = (i as f32 - 255.5) * step;
            let z = (j as f32 - 255.5) * step;
            let p = [x / 1170., z / 1170., 0.43];
            let rough = fbm(p, warp, seed, 6);
            let fold = fbm(p, 1.6, seed ^ 92, 4);
            let mut h = -80. + rough * 143.;
            for &(a, b, r, top) in &peaks {
                let d = (x - a + rough * 195.).hypot(z - b + fold * 156.) / r;
                if d < 1.5 {
                    h = h.max(
                        (1. - d).max(0.).powf(1.55 + 0.53 * hash(seed)) * top
                            + 96. * rough
                            + fold * 50.
                            - 48.,
                    );
                }
            }
            let d = x.hypot(z);
            let shore = 12. - 0.14 * z + 0.026 * x + 0.00016 * x * x + rough * d.min(480.) * 0.095;
            let t = ((d - 330.) / 680.).clamp(0., 1.);
            heights.push(mix(shore, h, t * t * (3. - 2. * t)).clamp(-190., 1800.));
        }
    }
    Some(encode_heights(512, step, heights))
}
pub(crate) fn foreign_climate(seed: u32, version: i32, plants: u32) -> Vec<u8> {
    let size = if version == 1 { 256 } else { 512 };
    let (heat, dry, fire) = [
        (0.96, 0.21, 0.),
        (0.39, 0.17, 0.),
        (0.85, 0.66, 0.),
        (0.94, 0.90, 0.),
        (0.22, 0.28, 0.),
        (0.85, 0.31, 0.88),
        (0.68, 0.30, 0.),
        (0.74, 0.44, 0.),
    ][(seed % if version == 1 { 6 } else { 8 }) as usize];
    let mut out = Vec::with_capacity(size * size * 4);
    for j in 0..size {
        for i in 0..size {
            let coord = |k: usize| {
                if version == 1 {
                    k as f32 - 128.
                } else {
                    (k as f32 + 0.5) * 0.5 - 128.
                }
            };
            let (x, z) = (coord(i), coord(j));
            let p = [x / 41., z / 41., 0.5];
            // Store a low-frequency view of the stand field for flights
            // above the mesh cutoff. Legacy maps keep opaque alpha.
            let transmittance = if version == 1 {
                255
            } else {
                let cover = cover(version, woodland(x * 78.125, z * 78.125, plants));
                (255. * (1. - (cover * 1.65).clamp(0., 1.))) as u8
            };
            let v = fbm(p, 1., seed, 4);
            let t = (p[0].hypot(p[1]) * 0.55).min(1.);
            let (heat, dry, fire) = if version >= CUSTOM {
                [
                    (0., 0., 0.),
                    (0.04, 0.18, 0.),
                    (0.30, 0.19, 0.),
                    (0.64, 0.31, 0.),
                    (0.94, 0.17, 0.),
                    (0.96, 0.96, 0.),
                    (0.97, 0.64, 0.94),
                ][(version & 7) as usize]
            } else if version == 1 {
                (heat, dry, fire)
            } else {
                let blend = (t * 1.55).min(1.);
                let target = 0.61 + 0.53 * fbm(p, 0.91, seed ^ 101, 3);
                (
                    mix(heat, target, blend),
                    mix(dry, 0.47 + 0.54 * fbm(p, 1.28, seed ^ 71, 3), blend),
                    fire * (1. - blend),
                )
            };
            out.extend([
                (255. * (heat + 0.29 * t * v)) as u8,
                (255. * (dry + 0.23 * t * noise(p, 2., seed ^ 77))) as u8,
                (255. * (fire - 0.38 * t * v.abs())) as u8,
                transmittance,
            ]);
        }
    }
    out
}

// Generator 2. A fault field bends across the whole landing region. The
// separate low-frequency shelf determines which parts break the waterline.
pub(crate) fn wildlands(
    seed: u32,
    cancel: &impl Fn() -> bool,
    ocean: f32,
    terrain: f32,
) -> Option<Vec<u8>> {
    let step = 20000. / 512.;
    let mut heights = Vec::with_capacity(512 * 512);
    let rand = |tag| hash(seed ^ tag);
    let (sn, cs) = (rand(201) * std::f32::consts::PI).sin_cos();
    let span = 2520. + 940. * rand(202);
    let sea = 36. + 97. * rand(203);
    let relief = 970. + 450. * rand(204);
    let start = 12. + 128. * (rand(205) * 0.5 + 0.5).powi(2);
    let lowland = rand(208);
    let start = if lowland < -0.44 {
        10. + start * 0.12
    } else {
        start
    };
    let rise = if lowland < -0.44 { -0.18 } else { 0. };
    let slope = 0.102 * rand(206) + rise;
    let gentle = |t: f32| {
        let t = t.clamp(0., 1.);
        t * t * (3. - 2. * t)
    };
    for j in 0..512 {
        if j % 8 == 0 && cancel() {
            return None;
        }
        for i in 0..512 {
            let x = (i as f32 - 255.5) * step;
            let z = (j as f32 - 255.5) * step;
            let d = x.hypot(z);
            let p = [(cs * x + sn * z) / span, (cs * z - sn * x) / span, 0.37];
            let bend = fbm(p, 1.47, seed ^ 211, 4);
            let q = [
                p[0] + 0.39 * bend,
                p[1] + 0.28 * noise(p, 2.6, seed ^ 214),
                0.81,
            ];
            let shelf = fbm(q, 0.94, seed ^ 215, 5);
            let fault = fbm([q[0], q[1] * 0.47, 0.31], 1.53, seed ^ 217, 5).abs();
            let spine = (1. - 1.78 * fault).max(0.);
            let field = fbm(p, 0.74, seed ^ 218, 3);
            let range = gentle((field + 0.22) * 1.55) * gentle((d - 430.) / 1250.);
            let upland = relief * range * spine.powf(1.35 + 0.45 * rand(207));
            let plain = sea + ocean * 950. + (shelf * 196. + bend * 43.) * terrain;
            // A small navigable apron blends into rolling terrain and then
            // the unmodified hinterland. No fixed beach or placed summits.
            let roll = fbm(p, 5., seed ^ 223, 3) * (19. + 9. * rand(224));
            let meadow =
                start + slope * z + 0.084 * rand(209) * x + roll * gentle((d - 35.) / 205.);
            let h = mix(meadow, plain, gentle((d - 94.) / (740. + 280. * rand(210))))
                + upland * terrain;
            heights.push(h.clamp(-242., 2160.));
        }
    }
    Some(encode_heights(512, step, heights))
}

// Continuous stand density on the sphere. Use Cartesian coordinates so
// opposite sides of the date line and all longitudes at a pole agree.
pub(crate) fn woodland(x: f32, z: f32, seed: u32) -> f32 {
    let (s, c) = (x / 100000.).sin_cos();
    let (y, r) = (z / 100000.).sin_cos();
    let p = [r * s * 100000., y * 100000., (r * c - 1.) * 100000.];
    let broad = noise(p, 1. / 205., seed ^ 0x73f0);
    let edge = noise(p, 1. / 62., seed ^ 0x11a5);
    let gap = noise(p, 1. / 23., seed ^ 0x99ed);
    let cover = broad + 0.53 * edge + 0.19 * gap;
    // At the starting glade let the forest approach from a seeded
    // direction. Only the near foreground is guaranteed to be open.
    let d = x.hypot(z);
    if d >= 210. {
        return cover;
    }
    let (sn, cs) = (hash(seed ^ 99) * 1.37).sin_cos();
    let side = if seed & 1 == 0 { 1. } else { -1. };
    let axis = (x * cs * side + z * sn) / d.max(1.);
    let thicket = axis * 0.84 + 0.33 * edge + 0.26 * hash(seed ^ 677);
    mix(cover, thicket, (1. - d / 210.).powi(2)) - (1. - d / 32.).max(0.)
}

pub const VERSION: i32 = 2;
// The high bits identify a designed world. The remaining bits travel in the
// existing recipe field. Older clients reject unknown recipes as read-only.
pub const CUSTOM: i32 = 0x30000;
pub fn supported(v: i32) -> bool {
    (1..=VERSION).contains(&v) || ((v & !0x7fff) == CUSTOM && (1..=6).contains(&(v & 7)))
}
pub fn option(v: i32, shift: u32) -> usize {
    if v >= CUSTOM {
        ((v >> shift) & 3) as usize
    } else {
        0
    }
}
pub fn temperature(v: i32) -> i32 {
    if v >= CUSTOM {
        v & 7
    } else {
        0
    }
}
pub fn cover(v: i32, raw: f32) -> f32 {
    let climate = [1., 0.07, 0.82, 1., 1.15, 0.33, 0.18][temperature(v) as usize];
    raw * climate * [1., 0.32, 1., 1.65][option(v, 5)]
}
