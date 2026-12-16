// Collision uses the full, unculled root set. The renderer's view cone,
// distance and mesh LOD must never affect the outcome of a step.
use super::*;
#[derive(Default)]
pub(in crate::render) struct Walk {
    pub active: bool,
    pub safe: Option<Camera>,
    cells: HashMap<Key, Chunk>,
}
fn position(cam: Camera) -> [f32; 2] {
    [cam.yaw * 100000., cam.pitch * 100000.]
}
fn moved(mut c: Camera, dx: f32, dz: f32) -> Camera {
    c.translate(dx / 100000., dz / 100000.);
    c
}

impl Walk {
    // A point query for feet and future plot corners. The error carries
    // the blocking surface normal so a glancing step can slide along it.
    pub fn support(&mut self, cam: Camera) -> Result<f32, [f32; 2]> {
        let [x, z] = position(cam);
        if let Some(s) = crate::render::foundations::surface_at([x, z]) {
            return s;
        }
        let h = height_at(x, z);
        let at = |dx, dz| {
            let [a, b] = position(moved(cam, dx, dz));
            height_at(a, b)
        };
        let normal = [at(0.5, 0.) - at(-0.5, 0.), at(0., 0.5) - at(0., -0.5)];
        if !h.is_finite()
            || h < 0.12
            || crate::river::bank(x, z) < 0.45
            || normal[0].hypot(normal[1]) > 0.72
        {
            return Err(normal);
        }
        if planet::home() {
            for [a, b, r] in crate::river::LODGES {
                if (a - x).hypot(b - z) < 1.58 * r + 0.3 {
                    return Err([x - a, z - b]);
                }
            }
        }
        if self.cells.len() > 48 {
            self.cells.clear();
        }
        for layer in 0..2 {
            for (key, _) in nearby(layer, x, z, 3., false) {
                for p in self
                    .cells
                    .entry(key)
                    .or_insert_with(|| generate(key))
                    .iter()
                {
                    if crate::render::foundations::removed(p[0], p[1])
                        || p[5] == 12.
                        || p[4] > 1120.
                        || (layer == 0 && (p[4] < 0.16 || p[4] > 875. || p[6] > 0.65))
                    {
                        continue;
                    }
                    let [a, b] = offset(x, z, p[0], p[1], cam.pitch.cos());
                    let r = if layer == 0 {
                        0.40 * (0.73 + 0.75 * p[3])
                    } else {
                        1.06 * (0.22 + 1.25 * p[3] * p[3])
                    };
                    if a * a + b * b < (0.32 + r).powi(2) {
                        if layer == 1 && crate::render::foundations::read(|g| g.jump > r * 1.15) {
                            continue;
                        }
                        return Err([a, b]);
                    }
                }
            }
        }
        Ok(h)
    }
    pub fn land(&mut self, c: &mut Camera) -> bool {
        if self.support(*c).is_err() {
            return false;
        }
        c.zoom = 512.;
        self.active = true;
        self.safe = Some(*c);
        true
    }
    pub fn back(&mut self, c: &mut Camera) -> bool {
        let mut pose = self.safe.unwrap_or_default();
        if !self.land(&mut pose) {
            pose = Camera::default();
            if !self.land(&mut pose) {
                return false;
            }
        }
        *c = pose;
        true
    }
    pub fn input(&mut self, cam: &mut Camera, x: f32, y: f32, zoom: f32) {
        if !x.is_finite() || !y.is_finite() || !zoom.is_finite() || zoom <= 0. {
            return;
        }
        if !self.active || zoom < 0.99999 {
            self.active = false;
            cam.input(x, y, zoom);
            return;
        }
        cam.input(x, 0., 1.);
        let dist = 18. * y.clamp(-1., 1.);
        let steps = (dist.abs() / 0.18).ceil() as usize;
        if steps > 0 {
            let mut h = self
                .support(*cam)
                .unwrap_or_else(|_| height_at(cam.yaw * 1e5, cam.pitch * 1e5));
            for _ in 0..steps {
                let (s, c) = cam.heading.sin_cos();
                let d = dist / steps as f32;
                let (dx, dz) = (d * s, d * c);
                let next = moved(*cam, dx, dz);
                let (target, ground) = match self.support(next) {
                    Ok(g) => (next, g),
                    Err([a, b]) => {
                        let projection = (a * dx + b * dz) / (a * a + b * b).max(1e-8);
                        let (tx, tz) = (dx - a * projection, dz - b * projection);
                        if tx.hypot(tz) < 0.12 * d.abs() {
                            break;
                        }
                        let slide = moved(*cam, tx * 0.82, tz * 0.82);
                        let Ok(g) = self.support(slide) else { break };
                        (slide, g)
                    }
                };
                if (ground - h).abs()
                    > if crate::render::foundations::enabled() {
                        0.52
                    } else {
                        0.16
                    }
                {
                    break;
                }
                *cam = target;
                h = ground;
            }
        }
        self.safe = Some(*cam);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn walking_shore_slide_and_return() {
        let mut walk = Walk::default();
        let mut c = Camera::default();
        assert!(walk.land(&mut c));
        walk.input(&mut c, 0., 1., 1.);
        assert!(c.pitch > 0. && c.pitch < 18. / 100000. && c.yaw.abs() > 1e-6);
        assert!((0.12..0.15).contains(&walk.support(c).unwrap()));
        let beach = c;
        walk.input(&mut c, 0., 0., 0.5);
        assert!(!walk.active);
        c.pitch = 0.004;
        assert!(!walk.land(&mut c));
        assert!(walk.back(&mut c));
        assert_eq!(c, beach);
        walk.input(&mut c, 0., -1., 1.);
        assert!(c.pitch < 0.);
    }
    #[test]
    fn inland_walk_flight_and_safe_return() {
        let mut w = Walk::default();
        let mut c = Camera::default();
        assert!(w.land(&mut c));
        w.input(&mut c, std::f32::consts::PI / 3.5, 0., 1.);
        // Walk south from the beach, sidestepping the grove's trunks.
        for _ in 0..13 {
            let old = c;
            w.input(&mut c, 0., 1., 1.);
            if (old.pitch - c.pitch) * 100000. < 10. {
                w.input(&mut c, 0.32, 0.22, 1.);
                w.input(&mut c, -0.32, 0., 1.);
            }
            assert!(w.support(c).is_ok());
        }
        assert!(position(c)[1] < -190. && w.support(c).unwrap() > 16.);
        let bluff = c;
        w.input(&mut c, 0., 0., 0.06);
        w.input(&mut c, 0., -1., 1.);
        assert!(!w.active && position(c)[1] < -1000.);
        assert!(w.back(&mut c));
        assert_eq!(c, bluff);
    }
    #[test]
    fn solids_and_grade() {
        let mut w = Walk::default();
        for l in [0, 1] {
            let p = generate(Key(l, -1, 0))
                .into_iter()
                .find(|p| p[4] > 0.16 && p[6] < 0.65)
                .unwrap();
            let pose = Camera {
                yaw: p[0] / 100000.,
                pitch: p[1] / 100000.,
                ..Default::default()
            };
            assert!(w.support(pose).is_err());
        }
        assert!((1900..2900).step_by(10).any(|i| {
            let z = i as f32;
            let pose = Camera {
                pitch: z / 100000.,
                ..Default::default()
            };
            (height_at(0., z + 0.5) - height_at(0., z - 0.5)).abs() > 0.8
                && w.support(pose).is_err()
        }));
    }
    #[test]
    fn polar_and_wrapped_chunks_have_one_owner() {
        for latitude in [-POLE + 0.05, -145000., 0., 145000., POLE - 0.05] {
            for layer in 0..4 {
                let keys = |x| nearby(layer, x, latitude, [360., 48., 13., 34.][layer], true);
                let a = keys(-CIRC * 0.5);
                let owners: HashSet<_> = a.iter().map(|x| x.0).collect();
                assert_eq!(owners.len(), a.len());
                assert!(owners.len() < 170);
                assert_eq!(owners, keys(CIRC * 0.5).iter().map(|x| x.0).collect());
                for key in owners.iter().take(2) {
                    assert!(generate(*key).iter().flatten().all(|v| v.is_finite()));
                }
            }
        }
        let mut c = Camera {
            pitch: 1.570793,
            zoom: 512.,
            ..Default::default()
        };
        c.translate(0., 0.00001);
        assert!(c.pitch < std::f32::consts::FRAC_PI_2 && c.yaw.abs() > 3.);
    }
}
