// Each layer has a different cell spacing. Chunk coordinates never depend
// on heading, zoom, quality or which thread generated the chunk.
use super::{hash, Batches, Detail, Root, View};
use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{self, Receiver, SyncSender};

const SIDE: i32 = 16;
const STEPS: [f32; 4] = [12., 4.8, 0.4, 1.65];
const ISLES: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/isles"));
const CLIMATE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/climate"));
const RIDGES: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/ridges"));
const RELIEF: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/relief"));
#[derive(Clone, Copy, Hash, PartialEq, Eq, Debug)]
struct Key(usize, i32, i32);
type Chunk = Vec<Root>;

// Decode before filtering, just like islandHeight in heights.glsl.
pub(in crate::render) fn terrain(x: f32, z: f32) -> (f32, f32) {
    let u = x * 0.0512 + 511.5;
    let v = z * 0.0512 + 511.5;
    let i = (v as usize * 1024 + u as usize) * 4;
    let read = |offset| {
        let p: usize = i + offset;
        u16::from_be_bytes([ISLES[p], ISLES[p + 1]]) as f32 / 24. - 256.
    };
    let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let h = lerp(
        lerp(read(0), read(4), u.fract()),
        lerp(read(4096), read(4100), u.fract()),
        v.fract(),
    );
    let h = if (1360. ..=2820.).contains(&z) && (0. ..=1760.).contains(&x) {
        crate::world::drainage::shape_bank(x, z, h, crate::river::section(z), 25.)
    } else {
        h
    };
    let slope = |k: usize| (ISLES[k] as f32 - 128.) / 80.;
    (h, slope(i + 2).hypot(slope(i + 3)))
}

// Bilinear, repeating atlas sampler for the global terrain. Only the
// first channel is needed for the ridge octaves.
fn sample(bytes: &[u8], width: usize, stride: usize, x: f32, z: f32) -> f32 {
    let height = bytes.len() / width / stride;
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
    let (u, v) = (x / 628318.53 + 0.5, z / 314159.27 + 0.5);
    let ridge = |u, v| sample(RIDGES, 512, 4, u, v) / 255.;
    let base = (sample(RELIEF, 2048, 2, u, v) - 128.) / 110.;
    let peaks = ridge(u * 7. + 0.522, v * 3.5 + 0.306);
    let fold = ridge(u * 13., v * 6.5) - 0.4;
    let spine = ridge(u * 26., v * 13.) - 0.4;
    let h = base + fold * 0.117 + spine * 0.039;
    let t = (h / 0.26).clamp(0., 1.);
    h * 230.
        + t * t * (3. - 2. * t) * (h * h * 890. + peaks.powi(3) * 1130. + fold * 195. + spine * 70.)
}

fn climate(x: f32, z: f32, h: f32) -> usize {
    let wet = if x * x + z * z < 6900. * 6900. {
        0.32
    } else {
        let ix = ((x / 628318.53 + 0.5) * 2048.) as i32;
        let iy = ((z / 314159.27 + 0.5) * 1024.) as usize;
        (RELIEF[2 * (iy * 2048 + ix.rem_euclid(2048) as usize) + 1] as f32 - 128.) / 80.
    };
    let mut heat = 1. - z.abs() / 314159.27 * 2.15;
    let mut dry = (0.43 - wet * 0.65).clamp(0., 1.);
    let local = ((9660. - x.hypot(z)) / 2500.).clamp(0., 1.);
    if local > 0. {
        let cell = |p: f32| ((p / 20000. + 0.5) * 256.) as usize;
        let i = (cell(z) * 256 + cell(x)) * 4;
        if CLIMATE[i + 2] > 120 {
            return 8;
        } // bare basalt
        heat += local * (CLIMATE[i] as f32 / 255. - heat);
        dry += local * (CLIMATE[i + 1] as f32 / 255. - dry);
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

fn generate(Key(layer, cx, cz): Key) -> Chunk {
    let step = STEPS[layer];
    let columns = (628318.53 / step).round() as i32;
    let density = [0.56, 0.32, 0.86, 0.72][layer];
    let seed = env!("ASTER_SEED").parse::<u32>().unwrap() ^ 734 ^ [3523, 8653, 16572, 24853][layer];
    let mut chunk = Vec::with_capacity((256. * density) as usize);
    // The strand's foreground anchor rocks belong to their regular stone cell.
    if layer == 1 && (cx, cz) == (-1, 0) {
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
            if byte(24) > density {
                continue;
            }
            let b = byte(24) / density;
            if layer == 2 && b < 0.45 && hash(wrapped.div_euclid(5), j.div_euclid(5), 79) % 3 == 0 {
                continue;
            }
            let x = (wrapped as f32 + 0.12 + byte(0) * 0.76) * step
                + ((i - wrapped) / columns) as f32 * 628318.53;
            let z = (j as f32 + 0.12 + byte(8) * 0.76) * step;
            // Reserve the connected channel before selecting species or building LODs.
            if crate::river::bank(x, z) < [2.1, 0.3, 0.18, 0.5][layer] {
                continue;
            }
            let (height, grade) = if x * x + z * z < 6900. * 6900. {
                terrain(x, z)
            } else if x * x + z * z > 9930. * 9930. {
                let h = global_height(x, z);
                if h < 0.035 || h > 1120. {
                    continue;
                }
                let slope = if layer == 1 {
                    0.
                } else {
                    (global_height(x + 5., z) - h).hypot(global_height(x, z + 5.) - h) / 5.
                };
                (h, slope)
            } else {
                (-999., 0.)
            };
            if height != -999. && height < 0.035 {
                continue;
            }
            if (1400. ..2100.).contains(&z)
                && crate::river::LODGES
                    .iter()
                    .any(|&[a, b, r]| (x - a).hypot(z - b) < 1.86 * r)
            {
                continue;
            }
            let kind = climate(x, z, height);
            if layer == 0 && (kind == 8 || (kind == 5 && b > 0.55) || (kind == 6 && b > 0.25)) {
                continue;
            }
            if layer >= 2 && (kind >= 6 || (kind == 4 && height > 730.)) {
                continue;
            }
            let rotation = if layer == 3 { -1. - byte(16) } else { byte(16) };
            chunk.push([x, z, rotation, b, height, kind as f32, grade, 0.]);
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
        std::thread::Builder::new()
            .name("aster-terrain".into())
            .spawn(move || {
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
        for (layer, step) in STEPS.into_iter().enumerate() {
            let radius = detail.ranges[layer];
            let margin = [7., 2.5, 0.55, 1.][layer];
            if eye >= [215., 36., 12., 12.][layer] {
                continue;
            }
            let side = step * SIDE as f32;
            let (cx, cz) = ((x / side).floor() as i32, (z / side).floor() as i32);
            let cols = (radius / (side * view.east_scale)).ceil() as i32;
            let rows = (radius / side).ceil() as i32;
            self.cache.retain(|&Key(l, i, j), _| {
                l != layer || ((i - cx).abs() <= cols + 1 && (j - cz).abs() <= rows + 1)
            });
            for j in cz - rows - 1..=cz + rows + 1 {
                for i in cx - cols - 1..=cx + cols + 1 {
                    let key = Key(layer, i, j);
                    if (i - cx).abs() > cols || (j - cz).abs() > rows {
                        if let Some(worker) = &self.worker {
                            if !self.cache.contains_key(&key)
                                && !self.pending.contains(&key)
                                && worker.jobs.try_send(key).is_ok()
                            {
                                self.pending.insert(key);
                            }
                        }
                        continue;
                    }
                    let chunk = self.cache.entry(key).or_insert_with(|| generate(key));
                    for &root in chunk.iter() {
                        let mut p = root;
                        let dx = (p[0] - x) * view.east_scale;
                        let dz = p[1] - z;
                        let depth = dx * sn + dz * cs;
                        let d2 = dx * dx + dz * dz;
                        if d2 > radius * radius
                            || depth < -margin
                            || (dx * cs - dz * sn).abs()
                                > view.half_width * depth.max(0.) + margin * (1. + view.half_width)
                        {
                            continue;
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
                        let detailed =
                            batch != 7 && d2 + eye * eye < visible_detail * visible_detail;
                        batches[batch + if detailed { 8 } else { 0 }].push(p);
                    }
                }
            }
        }
        // Ignore prefetched results from a layer disabled by ascent.
        self.cache
            .retain(|&Key(l, _, _), _| eye < [215., 36., 12., 12.][l]);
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
}
