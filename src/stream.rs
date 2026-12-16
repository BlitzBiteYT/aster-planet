// Each layer has a different cell spacing. Chunk coordinates never depend
// on heading, zoom, quality or which thread generated the chunk.
use super::{hash, Batches, Detail, Root, View};
use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{self, Receiver, SyncSender};

const SIDE: i32 = 16;
const STEPS: [f32; 4] = [12., 4.8, 0.4, 1.65];
use crate::{
    planet::{self, RIDGES},
    Camera,
};
fn spacing(layer: usize) -> f32 {
    if layer == 0 && planet::read(|p| p.version >= 2) {
        8.25
    } else {
        STEPS[layer]
    }
}
const CIRC: f32 = 628318.53;
const POLE: f32 = 157079.63;
#[derive(Clone, Copy, Hash, PartialEq, Eq, Debug)]
struct Key(usize, i32, i32);
type Chunk = Vec<Root>;

// Decode before filtering, just like islandHeight in heights.glsl.
pub(in crate::render) fn terrain(x: f32, z: f32) -> (f32, f32) {
    planet::read(|p| {
        let size = p.size;
        let u = x * (size as f32 / 20000.) + (size as f32 - 1.) * 0.5;
        let v = z * (size as f32 / 20000.) + (size as f32 - 1.) * 0.5;
        let i = (v as usize * size + u as usize) * 4;
        let read = |offset| {
            let k: usize = i + offset;
            u16::from_be_bytes([p.isles[k], p.isles[k + 1]]) as f32 / 24. - 256.
        };
        let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t;
        let h = lerp(
            lerp(read(0), read(4), u.fract()),
            lerp(read(size * 4), read(size * 4 + 4), u.fract()),
            v.fract(),
        );
        let h = if p.body == planet::HOME
            && (1360. ..=2820.).contains(&z)
            && (0. ..=1760.).contains(&x)
        {
            crate::world::drainage::shape_bank(x, z, h, crate::river::section(z), 25.)
        } else {
            h
        };
        let slope = |k: usize| (p.isles[k] as f32 - 128.) / 80.;
        (h, slope(i + 2).hypot(slope(i + 3)))
    })
}

// Bilinear, repeating atlas sampler for the global terrain. Only the
// first channel is needed for the ridge octaves.
fn sample(bytes: &[u8], width: usize, stride: usize, x: f32, z: f32) -> f32 {
    let height = bytes.len().div_ceil(width * stride);
    let (u, v) = (x * width as f32 - 0.5, z * height as f32 - 0.5);
    let (i, j) = (u.floor() as i32, v.floor() as i32);
    let at = |dx: i32, dz: i32| {
        let x = (i + dx).rem_euclid(width as i32) as usize;
        let z = (j + dz).rem_euclid(height as i32) as usize;
        bytes[(z * width + x) * stride] as f32
    };
    let row = |dz| at(0, dz) + (at(1, dz) - at(0, dz)) * (u - i as f32);
    row(0) + (row(1) - row(0)) * (v - j as f32)
}

// Match elevationAndSlope in heights.glsl, with finite differences at
// the chunk roots. The transition belt still uses the exact GPU blend.
pub(in crate::render) fn global_height(x: f32, z: f32) -> f32 {
    let (u, v) = uv(x, z);
    let ridge = |u, v| sample(RIDGES, 512, 4, u, v) / 255.;
    let base = planet::read(|p| (sample(&p.relief, p.width, 2, u, v) - 128.) / 110.);
    let peaks = ridge(u * 7. + 0.522, v * 3.5 + 0.306);
    let fold = ridge(u * 13., v * 6.5) - 0.4;
    let spine = ridge(u * 26., v * 13.) - 0.4;
    let h = base + fold * 0.117 + spine * 0.039;
    let t = (h / 0.26).clamp(0., 1.);
    let raw = h * 230.
        + t * t
            * (3. - 2. * t)
            * (h * h * 890. + peaks.powi(3) * 1130. + fold * 195. + spine * 70.);
    if z.abs() < 154000. {
        return raw;
    }
    let pole = planet::read(|p| {
        (sample(
            &p.relief,
            p.width,
            2,
            0.5,
            v.clamp(0.0005, 0.9995).round() * 0.999 + 0.0005,
        ) - 128.)
            / 110.
            * 230.
    });
    let t = ((POLE - z.abs()) / 3000.).clamp(0., 1.);
    pole + (raw - pole) * t * t * (3. - 2. * t)
}
fn uv(x: f32, z: f32) -> (f32, f32) {
    (
        (x / CIRC + 0.5).rem_euclid(1.),
        (z / 314159.27 + 0.5).clamp(0.0005, 0.9995),
    )
}
fn weight(x: f32, z: f32) -> f32 {
    let d = x.hypot(z);
    if d < 6900. {
        return 1.;
    }
    if d > 9930. {
        return 0.;
    }
    let coast = sample(RIDGES, 512, 4, x / 17300., z / 17300.) / 255.;
    let start = 6850. + coast * 1610.;
    let t = ((d + coast * 480. - start) / (9860. - start)).clamp(0., 1.);
    1. - t * t * (3. - 2. * t)
}
pub(in crate::render) fn height_at(x: f32, z: f32) -> f32 {
    let w = weight(x, z);
    if w == 0. {
        return global_height(x, z);
    }
    let local = terrain(x, z).0;
    if w == 1. {
        return local;
    }
    let global = global_height(x, z);
    global + (local - global) * w
}

fn climate(x: f32, z: f32, h: f32) -> usize {
    let local = weight(x, z);
    let (u, v) = uv(x, z);
    let wet = if local == 1. {
        0.32
    } else {
        planet::read(|p| (sample(&p.relief[1..], p.width, 2, u, v) - 128.) / 80.)
    };
    let mut heat = 1. - z.abs() / 314159.27 * 2.15;
    let mut dry = (0.43 - wet * 0.65).clamp(0., 1.);
    if local > 0. {
        let [temp, arid, fire] = planet::read(|p| {
            [0, 1, 2].map(|c| {
                sample(
                    &p.climate[c..],
                    p.climate_width(),
                    4,
                    x / 20000. + 0.5,
                    z / 20000. + 0.5,
                ) / 255.
            })
        });
        if fire * local > 0.47 {
            return 8;
        }
        heat += local * (temp - heat);
        dry += local * (arid - dry);
    }
    heat -= h.max(0.) * 0.00029;
    if heat < 0.43 {
        4
    } else if dry > 0.77 {
        6
    } else if dry > 0.53 {
        5
    } else if heat > 0.81 {
        3
    } else {
        0
    }
}

// Equal-length latitude bands narrow towards both poles. One canonical
// chunk key owns each meridian cell, including at the antimeridian.
fn bands(layer: usize, j: i32) -> i32 {
    let side = spacing(layer) * SIDE as f32;
    let lat = ((j as f32 + 0.5) * side).clamp(-POLE, POLE);
    let scale = if lat.abs() < 11000. {
        1.
    } else {
        (lat / 100000.).cos()
    };
    2 * ((CIRC * scale / (2. * side)).round() as i32).max(1)
}
fn nearby(layer: usize, x: f32, z: f32, radius: f32, prefetch: bool) -> Vec<(Key, bool)> {
    let side = spacing(layer) * SIDE as f32;
    let row = (z / side).floor() as i32;
    let rows = (radius / side).ceil() as i32;
    let pad = prefetch as i32;
    let mut keys = Vec::new();
    for j in row - rows - pad..=row + rows + pad {
        if j as f32 * side >= POLE || (j + 1) as f32 * side <= -POLE {
            continue;
        }
        let count = bands(layer, j);
        let center = if z.abs() < 10000. && x.abs() < 10000. {
            (x / side).floor() as i32
        } else {
            (x / CIRC * count as f32).floor() as i32
        };
        let cols = if z.abs() < 10000. && x.abs() < 10000. {
            rows
        } else {
            let dist = POLE - z.abs();
            if dist <= radius {
                count / 2
            } else {
                ((radius / (100000. * (z / 100000.).cos()))
                    .clamp(0., 1.)
                    .asin()
                    * count as f32
                    / std::f32::consts::TAU)
                    .ceil() as i32
                    + 1
            }
        };
        let span = (cols + pad).min(count / 2);
        for di in -span..=span.min(count / 2 - 1) {
            let i = (center + di + count / 2).rem_euclid(count) - count / 2;
            keys.push((Key(layer, i, j), di.abs() > cols || (j - row).abs() > rows));
        }
    }
    keys
}
fn offset(x: f32, z: f32, a: f32, b: f32, scale: f32) -> [f32; 2] {
    let mut dx = a - x;
    if dx.abs() > CIRC / 2. {
        dx -= dx.signum() * CIRC;
    }
    if z.abs() < 100000. {
        return [dx * scale, b - z];
    }
    let dl = dx as f64 / 100000.;
    let (s, c) = (z as f64 / 100000.).sin_cos();
    let (t, r) = (b as f64 / 100000.).sin_cos();
    [
        (100000. * r * dl.sin()) as f32,
        (100000. * (c * t - s * r * dl.cos())) as f32,
    ]
}

fn generate(Key(layer, cx, cz): Key) -> Chunk {
    let step = spacing(layer);
    let columns = bands(layer, cz) * SIDE;
    let starter = planet::home();
    let (version, plants) = planet::read(|p| (p.version, p.plants));
    let wild = version >= 2;
    let density = if wild {
        [0.88, 0.32, 0.86, 0.72]
    } else {
        [0.56, 0.32, 0.86, 0.72]
    }[layer];
    let seed = plants ^ 734 ^ [3523, 8653, 16572, 24853][layer];
    let mut chunk = Vec::with_capacity((256. * density) as usize);
    // The strand's foreground anchor rocks belong to their regular stone cell.
    if starter && layer == 1 && (cx, cz) == (-1, 0) {
        for [x, z, rotation, size] in [
            [-5.41, 6.72, 0.29, 0.79],
            [-4.36, 6.44, 0.23, 0.37],
            [-3.73, 6.53, 0.54, 0.19],
        ] {
            let (h, grade) = terrain(x, z);
            if h > 0. {
                chunk.push([x, z, rotation, size, h, 3., grade, 0.]);
            }
        }
    }
    for j in cz * SIDE..(cz + 1) * SIDE {
        for i in cx * SIDE..(cx + 1) * SIDE {
            let wrapped = (i + columns / 2).rem_euclid(columns) - columns / 2;
            let h = hash(wrapped, j, seed);
            let byte = |n: u32| ((h >> n) & 255) as f32 / 256.;
            // Shrubs use otherwise empty stone cells. Rocks keep their own
            // random stream, collision and distribution.
            let bush = wild && layer == 1 && byte(24) > density && byte(24) < 0.74;
            if wild && layer == 1 && !bush && byte(24) > 0.16 {
                continue;
            }
            if !bush && byte(24) > density {
                continue;
            }
            let mut b = if wild && layer == 1 && !bush {
                byte(24) / 0.16
            } else if bush {
                (byte(24) - density) / 0.42
            } else {
                byte(24) / density
            };
            if layer == 2 && b < 0.45 && hash(wrapped.div_euclid(5), j.div_euclid(5), 79) % 3 == 0 {
                continue;
            }
            let unit = wrapped as f32 + 0.12 + byte(0) * 0.76;
            let z = (j as f32 + 0.12 + byte(8) * 0.76) * step;
            if z.abs() >= POLE {
                continue;
            }
            let mut x = unit * CIRC / columns as f32;
            if z.abs() < 10500. {
                // Preserve the exact seed 734 lattice inside the hand-built bay.
                let regular = unit * step;
                let fade = ((regular.abs() - 10000.) / 10000.).clamp(0., 1.);
                x = regular + (x - regular) * fade;
            }
            if !starter && x.hypot(z) < (if wild && layer == 0 { 9. } else { 2. }) {
                continue;
            }
            // Reserve the connected channel before selecting species or building LODs.
            if crate::river::bank(x, z) < [2.1, 0.3, 0.18, 0.5][layer] {
                continue;
            }
            let (height, grade) = if x * x + z * z < 6900. * 6900. {
                terrain(x, z)
            } else {
                let h = height_at(x, z);
                if !(0.035..=1120.).contains(&h) {
                    continue;
                }
                let slope = if layer == 1 && !bush {
                    0.
                } else {
                    (height_at(x + 5. / (z / 100000.).cos().max(0.001), z) - h)
                        .hypot(height_at(x, z + 5.) - h)
                        / 5.
                };
                (h, slope)
            };
            if height < 0.035 {
                continue;
            }
            if starter
                && (1400. ..2100.).contains(&z)
                && crate::river::LODGES
                    .iter()
                    .any(|&[a, b, r]| (x - a).hypot(z - b) < 1.86 * r)
            {
                continue;
            }
            let mut kind = climate(x, z, height);
            if version >= planet::CUSTOM {
                if x.hypot(z) > 6900. {
                    kind = [0, 4, 4, 0, 3, 6, 8][(version & 7) as usize];
                }
                if (bush || layer >= 2) && byte(0) > planet::cover(version, 1.) {
                    continue;
                }
            }
            let mut stature = 0.;
            if wild && (layer == 0 || bush) {
                if height < 0.3 || height > 860. || grade > 0.58 {
                    continue;
                }
                let cover = planet::cover(version, crate::world::woodland(x, z, plants));
                let pick = hash(wrapped, j, plants ^ 0x9816);
                let unit = |shift: u32| ((pick >> shift) & 255) as f32 / 256.;
                if bush {
                    // Dense edges, occasional isolated scrub in the grass.
                    let chance = (0.83 - 0.99 * (cover - 0.07).abs()).clamp(0.065, 0.82);
                    if unit(0) > chance || height > 755. {
                        continue;
                    }
                    kind = 12;
                } else {
                    let dry = match kind {
                        5 => 0.14,
                        6 => 0.34,
                        8 => 0.26,
                        _ => 0.,
                    };
                    let chance = ((cover - dry - 0.035) * 2.8).clamp(0., 1.);
                    if b >= chance {
                        continue;
                    }
                    let v = unit(0);
                    kind = match kind {
                        4 if v < 0.52 => 10,
                        4 => 4,
                        3 if v < 0.46 => 3,
                        5 if v < 0.5 => 5,
                        6 if v < 0.58 => 6,
                        8 | 6 | 5 => 11,
                        _ if v < 0.19 => 10,
                        _ if v < 0.52 => 11,
                        _ if v < 0.9 => 9,
                        _ => 0,
                    };
                    b = unit(8);
                }
                stature = 0.62 + unit(16) * 0.92;
            } else if layer == 0
                && (kind == 8 || (kind == 5 && b > 0.55) || (kind == 6 && b > 0.25))
            {
                continue;
            }
            if layer >= 2 && (kind >= 6 || (kind == 4 && height > 730.)) {
                continue;
            }
            let rotation = if layer == 3 { -1. - byte(16) } else { byte(16) };
            chunk.push([x, z, rotation, b, height, kind as f32, grade, stature]);
        }
    }
    chunk
}

struct Worker {
    jobs: SyncSender<Key>,
    results: Receiver<(Key, Chunk)>,
}
impl Worker {
    fn start() -> Option<Self> {
        let (jobs, rx) = mpsc::sync_channel(64);
        let (tx, results) = mpsc::sync_channel(64);
        let world = planet::snapshot();
        std::thread::Builder::new()
            .name("aster-terrain".into())
            .spawn(move || {
                planet::bind(world);
                while let Ok(key) = rx.recv() {
                    if tx.send((key, generate(key))).is_err() {
                        break;
                    }
                }
            })
            .ok()?;
        Some(Self { jobs, results })
    }
}
#[derive(Default)]
pub(super) struct Stream {
    cache: HashMap<Key, Chunk>,
    pending: HashSet<Key>,
    worker: Option<Worker>,
    started: bool,
    previous: Option<[f32; 2]>,
    retained: HashSet<Key>,
    speculative: Vec<(f32, Key)>,
}
impl Stream {
    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.cache.len()
    }
    pub fn collect(&mut self, view: &View, eye: f32, detail: Detail, batches: &mut Batches) {
        for batch in batches.iter_mut() {
            batch.clear();
        }
        if !self.started {
            self.worker = Worker::start();
            self.started = true;
        }
        if let Some(worker) = &self.worker {
            while let Ok((key, chunk)) = worker.results.try_recv() {
                self.pending.remove(&key);
                self.cache.entry(key).or_insert(chunk);
            }
        }
        let [x, z] = view.position;
        let [sn, cs] = view.direction;
        self.retained.clear();
        self.speculative.clear();
        let [last_x, last_z] = self.previous.replace([x, z]).unwrap_or([x, z]);
        // Lead by up to one chunk. Discard velocity on teleports/seam crossings.
        let velocity = [x - last_x, z - last_z];
        let moving = velocity[0].hypot(velocity[1]) < 64.;
        let mut active_bytes = 0;
        for layer in 0..4 {
            let radius = detail.ranges[layer];
            let margin = if layer == 0 && planet::read(|p| p.version >= 2) {
                9.
            } else {
                [7., 2.5, 0.55, 1.][layer]
            };
            if eye >= [215., 36., 12., 12.][layer] {
                continue;
            }
            let side = SIDE as f32 * spacing(layer);
            let regular =
                x.abs() + radius + 2. * side < 10000. && z.abs() + radius + 2. * side < 10000.;
            let lead = |v: f32| {
                if moving {
                    (v * 12.).clamp(-side, side)
                } else {
                    0.
                }
            };
            for (key, outer) in nearby(layer, x, z, radius, true) {
                let dx = (key.1 as f32 + 0.5) * side - x;
                let dz = (key.2 as f32 + 0.5) * side - z;
                // Circumscribed disk plus the per-species root margin.
                // Outside the regular landing lattice keep spherical culling.
                let guard = side * 0.71;
                let depth = dx * sn + dz * cs;
                let hidden = regular
                    && (dx * dx + dz * dz > (radius + guard).powi(2)
                        || depth < -margin - guard
                        || (dx * cs - dz * sn).abs()
                            > view.half_width * depth.max(0.)
                                + (margin + guard) * (1. + view.half_width));
                if outer || hidden {
                    let priority = if regular {
                        ((dx - lead(velocity[0])).hypot(dz - lead(velocity[1])) - 0.22 * depth)
                            / radius
                    } else {
                        1.
                    };
                    self.speculative.push((priority, key));
                    continue;
                }
                self.retained.insert(key);
                let chunk = self.cache.entry(key).or_insert_with(|| generate(key));
                active_bytes += chunk.capacity() * size_of::<Root>();
                for &root in chunk.iter() {
                    let mut p = root;
                    let [dx, dz] = offset(x, z, p[0], p[1], view.east_scale);
                    let depth = dx * sn + dz * cs;
                    let d2 = dx * dx + dz * dz;
                    if d2 > radius * radius
                        || depth < -margin
                        || (dx * cs - dz * sn).abs()
                            > view.half_width * depth.max(0.) + margin * (1. + view.half_width)
                    {
                        continue;
                    }
                    if crate::render::foundations::obscures(p[0], p[1], layer) {
                        continue;
                    }
                    // Compress only the rendered canopy directly in front of
                    // the lens. Leave the canonical root and regrowth untouched.
                    if p[5] == 12. && d2 < 25. && crate::render::foundations::enabled() {
                        p[7] *= 0.31 + 0.69 * ((d2.sqrt() - 1.5) / 3.5).clamp(0., 1.);
                    }
                    p[0] = dx;
                    p[1] = dz;
                    let batch = match layer {
                        0 if d2 > (80. + p[3] * 30.).powi(2) || eye > 72. + p[3] * 26. => 7,
                        0 => p[5] as usize,
                        1 => 1,
                        _ => 2,
                    };
                    // Spend model triangles only where the facets can be seen.
                    // Stagger changes by root, independent of camera heading.
                    let near = [40., 19., 6.5, 0.][layer] * (0.85 + p[3] * 0.3);
                    let visible_detail = near
                        * match detail.foliage {
                            1 => 0.,
                            2 => 0.53,
                            _ => 1.,
                        };
                    let detailed = batch != 7 && d2 + eye * eye < visible_detail * visible_detail;
                    let index = if batch != 7 && p[5] >= 9. {
                        super::WOODS + (p[5] as usize - 9) + if detailed { 4 } else { 0 }
                    } else {
                        batch + if detailed { 8 } else { 0 }
                    };
                    batches[index].push(p);
                }
            }
        }
        // Keep visible chunks unconditionally. Budget the surrounding apron
        // including pending jobs. Worker channels are bounded independently.
        self.speculative
            .sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        let mut remaining = (4usize * 1024 * 1024).saturating_sub(active_bytes);
        let mut jobs = 0;
        for &(_, key) in &self.speculative {
            let reserve = self.cache.get(&key).map_or(256, Vec::capacity) * size_of::<Root>();
            if reserve > remaining {
                continue;
            }
            remaining -= reserve;
            self.retained.insert(key);
            if let Some(worker) = &self.worker {
                if jobs < 16
                    && !self.cache.contains_key(&key)
                    && !self.pending.contains(&key)
                    && worker.jobs.try_send(key).is_ok()
                {
                    self.pending.insert(key);
                    jobs += 1;
                }
            }
        }
        self.cache.retain(|key, _| self.retained.contains(key));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roots_follow_the_refined_bank_on_both_sides() {
        for z in (1480..2700).step_by(11).map(|n| n as f32) {
            let [center, water, width, _] = crate::river::section(z);
            for side in [-1., 1.] {
                let (h, _) = terrain(center + side * (width + 2.), z);
                assert!((h - water - 0.56).abs() < 0.001);
            }
        }
    }
    #[test]
    fn stream_banks_have_no_wet_roots() {
        for (layer, step) in STEPS.into_iter().enumerate() {
            for z in (1480..2700).step_by(40) {
                let side = step * SIDE as f32;
                let [center, _, width, _] = crate::river::section(z as f32);
                for x in [center - width, center, center + width] {
                    let chunk = generate(Key(
                        layer,
                        (x / side).floor() as i32,
                        (z as f32 / side).floor() as i32,
                    ));
                    assert!(chunk.iter().all(|p| crate::river::bank(p[0], p[1]) > 0.));
                }
            }
        }
    }
    #[test]
    fn climates_and_global_seam() {
        for (x, z, expected) in [
            (0., 0., 3),
            (-5400., 2880., 4),
            (3400., -4960., 5),
            (750., -4510., 6),
            (5660., 3130., 4),
            (4850., -1330., 8),
        ] {
            assert_eq!(climate(x, z, terrain(x, z).0), expected);
        }
        for z in [-90000., 0., 40000.] {
            assert!((global_height(-314159.27, z) - global_height(314159.27, z)).abs() < 0.1);
        }
    }
    #[test]
    fn spherical_cells_remain_stable_on_land_across_seam_and_pole() {
        // Use a dry relief fixture so a sea-only shot cannot pass vacuously.
        let previous = planet::snapshot();
        let mut dry = planet::Planet::starter();
        dry.width = 512;
        dry.relief = vec![158u8; 512 * 256 * 2].into();
        let dry = std::sync::Arc::new(dry);
        planet::bind(dry.clone());
        let mut cache = Stream::default();
        let mut batches = Batches::default();
        let mut view = View {
            position: [CIRC * 0.5, 100.],
            direction: [0., 1.],
            east_scale: 1.,
            half_width: 1.,
        };
        for z in [100., POLE - 3., -POLE + 3.] {
            view.position = [CIRC * 0.5, z];
            view.east_scale = (z / 100000.).cos();
            cache.collect(&view, 2., super::super::test_detail(3), &mut batches);
            let expected = batches.clone();
            assert!(expected[1].len() > 5);
            let elevation = height_at(view.position[0], z);
            planet::bind(previous.clone());
            cache = Stream::default();
            planet::bind(dry.clone());
            view.position[0] = -CIRC * 0.5;
            cache.collect(&view, 2., super::super::test_detail(3), &mut batches);
            assert_eq!(batches[1].len(), expected[1].len());
            for (a, b) in expected[1].iter().zip(&batches[1]) {
                assert_eq!(a[2..], b[2..]);
                assert!((a[0] - b[0]).abs() < 0.08 && (a[1] - b[1]).abs() < 0.08);
            }
            assert!((height_at(view.position[0], z) - elevation).abs() < 0.1);
        }
        planet::bind(previous);
    }
    #[test]
    fn cross_chunks_and_revisit() {
        let mut cache = Stream::default();
        let mut batches = Default::default();
        let mut view = View {
            position: [3400., -4960.],
            direction: [0., 1.],
            east_scale: 1.,
            half_width: 1.3,
        };
        cache.collect(&view, 2., super::super::test_detail(3), &mut batches);
        let start = batches.clone();
        assert!(!start[5].is_empty() && !start[7].is_empty());
        for i in 1..=50 {
            view.position[0] = 3400. + i as f32 * 11.;
            cache.collect(&view, 2., super::super::test_detail(3), &mut batches);
            assert!(cache.len() <= 49 + 25 + 81 + 49);
        }
        view.position[0] = 3400.;
        cache.collect(&view, 2., super::super::test_detail(2), &mut batches);
        assert_eq!(start[5], batches[5]);
        assert!(batches[7].len() < start[7].len());
        cache.collect(&view, 2., super::super::test_detail(3), &mut batches);
        assert_eq!(start, batches);
    }

    #[test]
    fn forest_cover_is_continuous_across_planet_boundaries() {
        let cover = |x, z| crate::world::woodland(x, z, 3001);
        for z in [-140000., 0., 78000.] {
            assert!((cover(-CIRC / 2., z) - cover(CIRC / 2., z)).abs() < 0.004);
        }
        for z in [-POLE, POLE] {
            assert!((cover(0., z) - cover(CIRC / 3., z)).abs() < 0.004);
        }
    }

    #[test]
    fn woodland_has_stands_open_plains_and_passable_bushes() {
        // Isolate the canopy from the waterline, altitude and slope tests.
        let previous = planet::snapshot();
        let mut p = planet::Planet::starter();
        p.version = 2;
        p.body.x = 67;
        p.plants = 392012;
        p.size = 512;
        p.isles = [28, 32, 128, 128].repeat(512 * 512).into();
        p.climate = [170, 69, 0, 255].repeat(512 * 512).into();
        planet::bind(std::sync::Arc::new(p));
        let mut empty = 0;
        let mut dense = 0;
        let mut species = HashSet::new();
        let mut low = 2f32;
        let mut high = 0f32;
        for x in -6..6 {
            for z in -6..6 {
                let stand = generate(Key(0, x, z));
                empty += usize::from(stand.is_empty());
                dense += usize::from(stand.len() > 140);
                for root in stand {
                    species.insert(root[5] as usize);
                    low = low.min(root[7]);
                    high = high.max(root[7]);
                    assert!(root[0].hypot(root[1]) >= 9.);
                }
            }
        }
        assert!(empty >= 5 && dense >= 5, "{empty} bare, {dense} dense");
        assert!(low < 0.7 && high > 1.47);
        assert!([9, 10, 11].iter().all(|k| species.contains(k)));
        let mut controller = walk::Walk::default();
        let mut scrub = 0;
        for r in generate(Key(1, 0, 0)) {
            let cam = Camera {
                yaw: r[0] / 100000.,
                pitch: r[1] / 100000.,
                ..Camera::default()
            };
            if r[5] == 12. {
                if controller.support(cam).is_ok() {
                    scrub += 1;
                }
            } else {
                assert!(controller.support(cam).is_err());
            }
        }
        assert!(scrub > 5);
        let mut stream = Stream::default();
        let mut batches = Batches::default();
        let view = View {
            position: [0., 0.],
            direction: [0., 1.],
            east_scale: 1.,
            half_width: 1.2,
        };
        let mut detail = super::super::test_detail(3);
        stream.collect(&view, 2., detail, &mut batches);
        let roots: Vec<_> = batches.iter().flatten().copied().collect();
        detail.foliage = 3;
        stream.collect(&view, 2., detail, &mut batches);
        assert_eq!(batches.iter().map(Vec::len).sum::<usize>(), roots.len());
        for p in roots {
            assert!(batches.iter().flatten().any(|v| *v == p));
        }
        planet::bind(previous);
    }
}

#[path = "walk.rs"]
mod walk;
pub(in crate::render) use walk::Walk;

// Use the exact root generator even when a graphics tier hides distant plants.
pub(in crate::render) fn resources([x, z]: [f32; 2], r: f32, mut f: impl FnMut([f32; 2], i32)) {
    for layer in 0..2 {
        for (key, _) in nearby(layer, x, z, r, false) {
            for p in generate(key) {
                if (p[0] - x).hypot(p[1] - z) > r
                    || p[4] > 1120.
                    || layer == 0 && (p[4] < 0.16 || p[4] > 875. || p[6] > 0.65)
                {
                    continue;
                }
                f([p[0], p[1]], if p[5] == 12. { 2 } else { layer as i32 });
            }
        }
    }
}
