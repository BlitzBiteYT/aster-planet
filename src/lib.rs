mod planet;
mod quality;
mod river;
mod world;
pub use world::{archipelago, bake, climate, clouds, island, relief, ridge};
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    pub heading: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub zoom: f32,
}
impl Default for Camera {
    fn default() -> Self {
        Self {
            heading: 0.,
            yaw: 0.,
            pitch: 0.,
            zoom: 1.,
        }
    }
}
impl Camera {
    pub fn input(&mut self, x: f32, y: f32, z: f32) {
        if !x.is_finite() || !y.is_finite() || !z.is_finite() || z <= 0. {
            return;
        }
        use std::f32::consts::*;
        let turn = ((self.zoom - 40.) / 70.).clamp(0., 1.);
        let speed = (self.descent().0 * 1.13 + 85.) / 100000.;
        let (sn, cs) = self.heading.sin_cos();
        let pan = if self.zoom <= 12. {
            2.5 / self.zoom
        } else {
            speed
        };
        let east = -x.clamp(-10., 10.) * (1. - turn) * pan + y * turn * sn * speed;
        let north = y * pan * (1. - turn + turn * cs);
        if x * turn != 0. {
            self.heading = (self.heading - x * turn * 3.5).rem_euclid(TAU);
        }
        if turn == 0. {
            self.shift(east, north);
        } else {
            self.translate(
                east / (1. - turn + turn * self.pitch.cos().max(0.025))
                    * self.pitch.cos().max(0.025),
                north,
            );
        }
        self.zoom = (self.zoom * z).clamp(1., 512.);
    }
    // Follow the local tangent plane at high latitude and parallel transport
    // the heading when crossing a pole. Keep tiny movements in double precision.
    fn translate(&mut self, east: f32, north: f32) {
        if east == 0. && north == 0. {
            return;
        }
        if self.pitch.abs() < 1. {
            self.shift(east / self.pitch.cos(), north);
            return;
        }
        let (s, c) = (self.pitch as f64).sin_cos();
        let a = c - north as f64 * s;
        let b = s + north as f64 * c;
        let da = (east as f64).atan2(a);
        self.pitch = b.atan2(a.hypot(east as f64)) as f32;
        self.heading = (self.heading + (da * s) as f32).rem_euclid(std::f32::consts::TAU);
        self.shift(da as f32, 0.);
    }
    fn shift(&mut self, east: f32, north: f32) {
        use std::f32::consts::*;
        // Adding PI on every frame rounds a stationary camera by up to a
        // centimetre near the prime meridian. Only wrap at the actual seam.
        self.yaw += east;
        if self.yaw.abs() > PI {
            self.yaw = (self.yaw + PI).rem_euclid(TAU) - PI;
        }
        self.pitch = (self.pitch + north).clamp(-FRAC_PI_2, FRAC_PI_2);
    }
    /// Clearance in metres and downward pitch in radians.
    pub fn descent(&self) -> (f32, f32) {
        let t = ((self.zoom.max(12.) / 12.).ln() / (512_f32 / 12.).ln()).clamp(0., 1.);
        let eye = 2. * (9172_f32).powf(1. - t) * (12. / self.zoom).max(1.);
        let k = (t * 1.32).min(1.);
        let tilt = std::f32::consts::FRAC_PI_2 - 1.687 * k * k * (3. - 2. * k);
        (eye, tilt)
    }
}
pub fn grid(n: usize) -> Vec<u16> {
    assert!(n <= 255);
    let mut indices = Vec::with_capacity(n * n * 6);
    for y in 0..n {
        for x in 0..n {
            let a = (y * (n + 1) + x) as u16;
            let b = a + n as u16 + 1;
            indices.extend([a, b, a + 1, a + 1, b, b + 1]);
        }
    }
    indices
}
pub struct Budget {
    pub percent: i32,
    count: u32,
    total: f32,
}
impl Default for Budget {
    fn default() -> Self {
        Self {
            percent: 100,
            count: 0,
            total: 0.,
        }
    }
}
impl Budget {
    pub fn tick(&mut self, ms: f32) {
        self.tick_target(ms, false);
    }
    fn tick_target(&mut self, ms: f32, slow: bool) {
        self.count += 1;
        self.total += ms.min(50.);
        if self.count >= 90 {
            let avg = self.total / self.count as f32 / if slow { 2. } else { 1. };
            if avg > 17.2 {
                self.percent = (self.percent - 15).max(55)
            } else if avg < 16.95 {
                self.percent = (self.percent + 10).min(100)
            }
            self.total = 0.;
            self.count = 0;
        }
    }
}
mod render;

/// A six-minute day. The first view faces north over the lagoon.
pub struct Solar {
    phase: f32,
}
impl Default for Solar {
    fn default() -> Self {
        Self { phase: 0. }
    }
}
impl Solar {
    pub fn select(&mut self, index: usize) {
        self.phase = [0., 0.195, 0.278, 0.5, 0.785][index % 5];
    }
    pub fn advance(&mut self, seconds: f32) {
        self.phase = (self.phase + seconds / 360.).rem_euclid(1.);
    }
    pub fn sun(&self) -> [f32; 3] {
        let t = self.phase * std::f32::consts::TAU;
        // Linger near the horizon while preserving the six-minute period.
        let arc = t + 0.25 * (2. * t).sin();
        let altitude = arc.cos() * 0.82;
        let bearing = arc - 0.972;
        let (x, z) = bearing.sin_cos();
        [x * altitude.cos(), altitude.sin(), z * altitude.cos()]
    }
}

/// A filled center and a stack of square annuli. Each outer boundary
/// coincides with the inner boundary of the next, twice-as-wide layer.
pub fn rings(n: usize, levels: usize) -> Vec<u16> {
    assert!(n % 4 == 0 && n > 0 && levels * (n + 1) * (n + 1) <= 65535);
    let mut indices = Vec::new();
    let base = grid(n);
    let hole = n / 4..3 * n / 4;
    for layer in 0..levels {
        for (i, cell) in base.chunks_exact(6).enumerate() {
            if layer != 0 && hole.contains(&(i % n)) && hole.contains(&(i / n)) {
                continue;
            }
            let first = (layer * (n + 1) * (n + 1)) as u16;
            indices.extend(cell.iter().map(|&v| v + first));
        }
    }
    indices
}
