// Settings values are the indices shown in android/Options.java. Zero means
// follow the preset. A manual choice always wins, even in adaptive mode.
#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Settings {
    pub preset: i32,
    pub distance: i32,
    pub resolution: i32,
    pub foliage: i32,
    pub reflections: i32,
    pub shadows: i32,
    pub clouds: i32,
    pub slow: bool,
    pub no_flash: bool,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Detail {
    pub ranges: [f32; 4], // trees, rocks, close grass, tall grass
    pub foliage: i32,
}
#[derive(Clone, Copy)]
pub(crate) struct Quality {
    pub detail: Detail,
    pub resolution: i32,
    pub reflections: i32,
    pub shadows: i32,
    pub clouds: bool,
}
impl Settings {
    pub fn resolve(self, budget: i32, w: i32, h: i32) -> Quality {
        let auto = self.preset == 0;
        let tier = if auto { 3 } else { self.preset };
        let select = |override_value: i32, default: i32| {
            if override_value == 0 {
                default
            } else {
                override_value
            }
        };
        let distance = select(self.distance, if auto && budget < 65 { 2 } else { tier });
        let ranges = match distance {
            1 => [160., 30., 7., 20.],
            2 => [255., 40., 10., 27.],
            3 => [360., 48., 13., 34.],
            _ => [640., 82., 18., 51.],
        };
        let foliage = select(
            self.foliage,
            if auto && budget < 90 { 2 } else { tier.min(3) },
        );
        let reflections = select(
            self.reflections,
            if auto && budget < 80 { 2 } else { tier.min(3) },
        );
        let shadows = select(
            self.shadows,
            if tier == 1 || (auto && budget < 60) {
                1
            } else {
                2
            },
        );
        let clouds = select(
            self.clouds,
            if tier < 3 || (auto && budget < 70) {
                1
            } else {
                2
            },
        ) == 2;
        // Render into a stable native window. Auto and High use the original
        // pixel budget, Ultra can reach the panel's real pixel dimensions.
        let cap = (850_000. / (w.max(1) as f32 * h.max(1) as f32))
            .sqrt()
            .min(1.);
        let scale = match self.preset {
            0 => budget as f32 * cap,
            1 => 65. * cap,
            2 => 85. * cap,
            3 => 100. * cap,
            _ => 100.,
        };
        let resolution = match self.resolution {
            1 => 55,
            2 => 70,
            3 => 85,
            4 => 100,
            _ => (scale.round() as i32).clamp(1, 100),
        };
        Quality {
            detail: Detail { ranges, foliage },
            resolution,
            reflections,
            shadows,
            clouds,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn frame_target_changes_the_adaptive_budget() {
        let mut budget = crate::Budget::default();
        for (ms, expected) in [(33.33, 100), (45., 85), (32., 95)] {
            for _ in 0..90 {
                budget.tick_target(ms, true);
            }
            assert_eq!(budget.percent, expected);
        }
    }
    #[test]
    fn independent_choices_survive_budget_changes() {
        let mut settings = Settings {
            distance: 4,
            resolution: 1,
            foliage: 3,
            reflections: 3,
            clouds: 2,
            ..Settings::default()
        };
        for tier in 0..=4 {
            settings.preset = tier;
            let q = settings.resolve(55, 1920, 1080);
            assert_eq!(q.resolution, 55);
            assert_eq!(q.detail.ranges[0], 640.);
            assert_eq!(q.detail.foliage, 3);
            assert!(q.clouds && q.reflections == 3);
        }
        assert_eq!(
            Settings {
                preset: 4,
                ..Settings::default()
            }
            .resolve(55, 1920, 1080)
            .resolution,
            100
        );
        assert!(Settings::default().resolve(100, 1920, 1080).resolution < 70);
    }
}

// The long frame budget tracks sustained load. This shorter window reacts
// to missed deadlines during motion without penalizing a single upload.
#[derive(Default)]
pub(crate) struct Motion {
    still: f32,
    elapsed: f32,
    samples: u32,
    missed: u32,
    peak: f32,
    pressure: i32,
    extra: i32,
    hold: f32,
}
impl Motion {
    pub fn tick(&mut self, ms: f32, delta: [f32; 3], slow: bool, budget: i32) {
        if !(0.0..=250.).contains(&ms) || ms == 0. {
            return;
        }
        let [x, y, z] = delta;
        let velocity = (x.abs() + y.abs() + (z - 1.).abs()) * 1000. / ms;
        self.still = if velocity > 0.015 {
            0.
        } else {
            self.still + ms
        };
        self.peak = self.peak.max(velocity);
        self.elapsed += ms;
        self.hold = (self.hold - ms).max(0.);
        self.samples += 1;
        let target = if slow { 33.333 } else { 16.667 };
        self.missed += (ms > 1.21 * target) as u32;
        if self.elapsed < 250. {
            return;
        }
        if self.missed * 4 >= self.samples {
            if self.extra > 0 {
                self.extra = (self.extra - 8).max(0);
                self.hold = 2000.;
            }
            if self.peak > 0.12 {
                self.pressure = (self.pressure + if self.peak > 0.85 { 10 } else { 5 }).min(25);
            }
        } else if self.missed == 0 && self.elapsed / self.samples as f32 <= target * 1.025 {
            if self.still >= 500. {
                if self.pressure > 0 {
                    self.pressure = (self.pressure - 5).max(0);
                } else if budget == 100 && self.hold == 0. {
                    self.extra = (self.extra + 4).min(35);
                }
            } else {
                self.pressure = (self.pressure - 2).max(0);
            }
        }
        if self.still < 500. || budget < 100 {
            self.extra = (self.extra - 5).max(0);
        }
        self.elapsed = 0.;
        self.peak = 0.;
        self.samples = 0;
        self.missed = 0;
    }
    pub fn quality(&self, settings: Settings, budget: i32, w: i32, h: i32, heat: i32) -> Quality {
        if settings.preset != 0 {
            return settings.resolve(budget, w, h);
        }
        // Drop mirror and secondary cloud detail before losing more pixels.
        let load = self.pressure + heat;
        let mut q = settings.resolve((budget - load * 2).max(55), w, h);
        if settings.resolution == 0 {
            let cap = (850_000. / (w.max(1) as f32 * h.max(1) as f32))
                .sqrt()
                .min(1.);
            let extra = if heat == 0 && budget == 100 {
                self.extra
            } else {
                0
            };
            let scale = (budget - (load - 10).max(0) + extra).max(55);
            q.resolution = ((cap * scale as f32).round() as i32).clamp(1, 100);
        }
        q
    }
}

#[cfg(test)]
mod motion_tests {
    use super::*;
    #[test]
    fn pressure_then_rest_and_manual_choices() {
        let mut m = Motion::default();
        let auto = Settings::default();
        let quality = |m: &Motion| m.quality(auto, 100, 2400, 1080, 0);
        let start = quality(&m);
        for _ in 0..24 {
            m.tick(32., [0.1, 0., 1.], false, 100);
        }
        assert!(quality(&m).resolution < start.resolution && !quality(&m).clouds);
        for _ in 0..250 {
            m.tick(16.67, [0., 0., 1.], false, 100);
        }
        assert!(quality(&m).resolution > start.resolution);
        let hot = m.quality(auto, 100, 2400, 1080, 25);
        assert!(hot.resolution < start.resolution && hot.reflections == 2);
        let fixed = Settings {
            resolution: 4,
            reflections: 3,
            ..auto
        };
        let q = m.quality(fixed, 55, 2400, 1080, 25);
        assert_eq!((q.resolution, q.reflections), (100, 3));
    }
}
