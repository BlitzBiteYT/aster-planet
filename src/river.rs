pub(crate) const LODGES: [[f32; 3]; 3] = [
    [934., 1551., 3.72],
    [951., 1562., 2.58],
    [992., 2003., 3.52],
];
// CPU access to the exact RGBA32F rows used by waterways.glsl. All shipped
// targets are little-endian. The texture is one texel wide per cross-section.
use crate::world::drainage::{self, Section};

pub(crate) fn section(z: f32) -> Section {
    crate::planet::read(|data| {
        drainage::sample(z, |j| {
            let start = j * 16;
            std::array::from_fn(|i| {
                let p = start + i * 4;
                f32::from_le_bytes(data.river[p..p + 4].try_into().unwrap())
            })
        })
    })
}

pub(crate) fn bank(x: f32, z: f32) -> f32 {
    if !crate::planet::home() || !(1280. ..=2820.).contains(&z) || !(0. ..=1760.).contains(&x) {
        return f32::INFINITY;
    }
    drainage::distance(x, z, section(z))
}

#[cfg(test)]
mod tests {
    use super::*;
    use drainage::{LAKE_SPILL, OUTLET, ROWS, SOURCE, STEP};
    #[test]
    fn course_never_climbs_on_the_way_to_the_sea() {
        let mut last = section(OUTLET);
        assert_eq!(last[1], 0.);
        assert!(section(SOURCE)[1] > 350.);
        for j in 1..=(ROWS - 1) * 10 {
            let z = OUTLET + j as f32;
            let here = section(z);
            assert!(here.iter().all(|v| v.is_finite()));
            assert!(here[1] >= last[1], "{z} {here:?} {last:?}");
            assert!((here[0] - last[0]).abs() <= 1.001 && here[2] > 8.);
            if (1910. ..=2010.).contains(&z) {
                assert_eq!(here[1], LAKE_SPILL);
            }
            if z > 1400. {
                assert!(bank(here[0], z) < -8.);
            }
            last = here;
        }
        // The same world row is used from both sides of every tree chunk.
        for boundary in (8..=14).map(|i| i as f32 * 192.) {
            let left = section(boundary - 0.001);
            let right = section(boundary + 0.001);
            assert!((left[1] - right[1]).abs() < 0.02);
            assert!(bank(left[0], boundary + 0.001) < 0.);
        }
        assert_eq!(STEP, 10.);
    }
}
