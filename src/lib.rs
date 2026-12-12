mod world;
pub use world::{bake, relief, ridge};
pub struct Camera {
    pub yaw: f32,
    pub pitch: f32,
    pub zoom: f32,
}
impl Default for Camera {
    fn default() -> Self {
        Self {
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
        self.yaw = (self.yaw - x.clamp(-10., 10.) * 2.5 / self.zoom + PI).rem_euclid(TAU) - PI;
        self.pitch = (self.pitch + y * 2.5 / self.zoom).clamp(-FRAC_PI_2, FRAC_PI_2);
        self.zoom = (self.zoom * z).clamp(1., 12.);
    }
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
        self.count += 1;
        self.total += ms.min(50.);
        if self.count >= 90 {
            let avg = self.total / self.count as f32;
            if avg > 18. {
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
