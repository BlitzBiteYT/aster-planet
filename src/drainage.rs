// Solve a south-draining catchment before building terrain tiles. The three
// downhill neighbours lie one row closer to the lagoon. Processing that row
// first gives every cell a spill height and one stable downstream owner.
pub const PLUNGE: [[f32; 2]; 3] = [[-354., 958.], [262., 624.], [1045., 1118.]];
pub const ROWS: usize = 151;
pub const OUTLET: f32 = 1200.;
pub const STEP: f32 = 10.;
pub const SOURCE: f32 = OUTLET + STEP * (ROWS - 1) as f32;
pub const LAKE_SPILL: f32 = 112.;
pub type Section = [f32; 4]; // east, water elevation, half-width, whitewater
pub type Route = [Section; ROWS];

fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

// A small, directed watershed on the volcano's seaward face. A minimax pass
// fills pits to their lowest reachable sill instead of following local minima.
pub fn route(height: impl Fn(f32, f32) -> f32) -> Route {
    const COLS: usize = 161;
    let east = |i: usize| 80. + i as f32 * STEP;
    let mut prev = [0_f32; COLS];
    let mut drainage = Vec::with_capacity(ROWS);
    for j in 0..ROWS {
        let mut row = [(0, 0.); COLS];
        for (i, cell) in row.iter_mut().enumerate() {
            let h = height(east(i), OUTLET + STEP * j as f32);
            if j == 0 {
                // Only the open sea is an outlet. Dry rim cells cannot drain
                // into another catchment through the edge of this grid.
                *cell = (i, if h <= 0. { 0. } else { f32::INFINITY });
                continue;
            }
            let mut next = i;
            let mut sill = prev[i] + 0.14;
            for k in [i.saturating_sub(1), (i + 1).min(COLS - 1)] {
                if prev[k] + 0.22 < sill {
                    next = k;
                    sill = prev[k] + 0.22;
                }
            }
            *cell = (
                next,
                if h <= 0. && prev[next] == 0. {
                    0.
                } else {
                    h.max(sill)
                },
            );
        }
        prev = row.map(|(_, level)| level);
        drainage.push(row);
    }
    let mut path = [[0.; 2]; ROWS];
    let mut col = 44; // spring on the eastern shoulder, 520 m east
    for j in (0..ROWS).rev() {
        let (next, level) = drainage[j][col];
        path[j] = [east(col), level];
        col = next;
    }
    // Filter in world space, once for the entire course. A positive kernel
    // preserves the monotone profile and rounds off diagonal grid turns.
    let mut result = [[0.; 4]; ROWS];
    for (j, sample) in result.iter_mut().enumerate() {
        let z = OUTLET + STEP * j as f32;
        let mut x = 0.;
        let mut water = 0.;
        for k in -3_i32..=3 {
            let weight = (4 - k.abs()) as f32 / 16.;
            let [u, h] = path[(j as i32 + k).clamp(0, ROWS as i32 - 1) as usize];
            x += u * weight;
            water += h * weight;
        }
        let pool = ease((z - 1860.) / 68.) * ease((2060. - z) / 70.);
        // The designed lake has one flat surface and a lip at its outlet.
        // Taper the pool into the neighbouring reaches without an uphill step.
        if (1910. ..=2010.).contains(&z) {
            water = LAKE_SPILL;
        } else if z < 1910. {
            water = water.min(LAKE_SPILL - (1910. - z) * 0.014);
        } else {
            water = water.max(LAKE_SPILL + (z - 2010.) * 0.014);
        }
        let width = 13.5
            + 3. * (z * 0.031).sin()
            + 2. * (z * 0.013).cos()
            + 27. * pool
            + 16. * ease((z - 2630.) / 60.)
            + 17. * ease((1630. - z) / 150.);
        *sample = [x, water, width, 0.];
    }
    for j in 1..ROWS {
        let slope = (result[j][1] - result[j - 1][1]) / STEP;
        result[j][3] = ease((slope - 0.21) / 0.76);
    }
    result
}

pub fn sample(z: f32, row: impl Fn(usize) -> Section) -> Section {
    let n = ((z - OUTLET) / STEP).clamp(0., (ROWS - 1) as f32);
    let i = n as usize;
    let (a, b) = (row(i), row((i + 1).min(ROWS - 1)));
    std::array::from_fn(|k| super::mix(a[k], b[k], n.fract()))
}

pub fn distance(x: f32, z: f32, [east, _, width, _]: Section) -> f32 {
    (x - east).hypot((z - SOURCE).max(0.)) - width
}

// Incise the atlas as well as the continuous near-field cross-section. The
// coarsest terrain rings and the orbital map then see the same valley.
pub fn carve(x: f32, z: f32, h: f32, section: Section) -> f32 {
    shape_bank(x, z, h, section, 100.)
}

// The baked atlas uses a broad blend. Roots and GPU vertices use a second,
// narrower blend on top of the interpolated atlas. See heights.glsl.
pub fn shape_bank(x: f32, z: f32, h: f32, section: Section, outer: f32) -> f32 {
    let d = distance(x, z, section);
    if d >= outer || z <= 1360. {
        return h;
    }
    let weight = ease((z - 1360.) / 120.) * (1. - ease((d - 6.) / (outer - 6.)));
    let bank = section[1] + (d * 0.28).clamp(-4., 12.);
    super::mix(h, bank, weight)
}
