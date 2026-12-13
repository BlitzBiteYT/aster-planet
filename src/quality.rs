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
