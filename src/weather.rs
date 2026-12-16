use super::*;
#[derive(Default)]
pub(super) struct Weather {
    pub mode: i32,
    pub seconds: f32,
    pub thunder: bool,
}
#[derive(Clone, Copy)]
pub(super) struct Air {
    pub world: [f32; 4],  // temperature, density, celestial seed, quality tier
    pub event: [f32; 4],  // precipitation kind, clearance, solar phase, bolt distance
    pub values: [f32; 4], // bank cover, precipitation, fog, lightning
    pub field: [f32; 4],  // world-space center, clock, signed detail (negative = auto)
}
// Stream 5 is reserved for appearance. Preserve the five legacy families
// and use independent bytes for the Wildlands pigment variations.
fn palette(body: planet::Body, version: i32) -> [f32; 4] {
    if body == planet::HOME {
        return [0.; 4];
    }
    let seed = body.seed(version, 5);
    let family = (1 + seed % 5) as f32;
    if version == 1 {
        return [family, 0., 0., 0.];
    }
    let [_, leaf, sky, sand] = seed.to_le_bytes();
    let signed = |v: u8| v as f32 / 127.5 - 1.;
    [family, signed(leaf), signed(sky), signed(sand)]
}

impl Air {
    pub unsafe fn bind(self, slots: [i32; 5]) {
        let [family, leaf, sky, sand] = planet::read(|p| palette(p.body, p.version));
        glUniform4f(slots[2], family, leaf, sky, sand);
        let [a, b, c, d] = self.world;
        glUniform4f(slots[3], a, b, c, d);
        let [a, b, c, d] = self.event;
        glUniform4f(slots[4], a, b, c, d);
        for (slot, [a, b, c, d]) in slots.into_iter().zip([self.values, self.field]) {
            glUniform4f(slot, a, b, c, d);
        }
    }
    pub unsafe fn slots(id: u32) -> [i32; 5] {
        glUseProgram(id);
        glUniform1i(glGetUniformLocation(id, c"riverMap".as_ptr().cast()), 8);
        glUniform1i(glGetUniformLocation(id, c"cloudsTex".as_ptr().cast()), 4);
        [c"storm", c"front", c"prism", c"worldInfo", c"eventInfo"]
            .map(|s| glGetUniformLocation(id, s.as_ptr().cast()))
    }
}
fn ramp(x: f32) -> f32 {
    let t = x.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
impl Weather {
    pub fn tick(&mut self, cam: &Camera, ms: f32, action: i32, quality: i32) -> Air {
        if (20..=32).contains(&action) {
            self.mode = action - 20;
            self.seconds = 0.;
        }
        if matches!(action, 1 | 6..=15) {
            self.seconds = 0.;
        }
        let prev = self.seconds;
        self.seconds = (prev + ms.clamp(0., 50.) * 0.001) % 360.;
        let t = self.seconds;
        let (x, z) = (cam.yaw * 100000., cam.pitch * 100000.);
        let altitude = cam.descent().0;
        let low = 1. - ramp((altitude - 380.) / 900.);
        let phase = t * std::f32::consts::TAU / 90. - cam.yaw * 34. - cam.pitch * 16.;
        let wet = 0.5 - 0.5 * phase.cos();
        let (temperature, density, seed, preference) = planet::read(|p| {
            let v = p.version;
            let temp = if p.body == planet::HOME {
                0
            } else if v >= planet::CUSTOM {
                planet::temperature(v)
            } else {
                [4, 2, 4, 5, 1, 6, 3, 3][p.biome() as usize]
            };
            (
                temp,
                [1., 0.59, 1., 1.54][planet::option(v, 9)],
                (p.body.seed(v, 7) % 997) as f32,
                planet::option(v, 13),
            )
        });
        let mode = if self.mode == 0 {
            [0, 1, 2, 4][preference]
        } else {
            self.mode
        };
        let (cover, rain, fog, charge) = match mode {
            7 => (0.66, 0.57, 0.3, 0.),
            8 => (1., 1., 0.96, 0.),
            9 => (0.59, 0.91, 0.94, 0.),
            10 => (0.92, 0.7, 0.68, 0.75),
            11 => (0.34, 0., 0.13, 0.),
            12 => (0.6, 0.29, 0.14, 0.),
            1 => (0., 0., 0., 0.),
            2 => (0.63, 0., 0.06, 0.),
            3 => (0.85, 0.68, 0.46, 0.),
            4 => (1., 1., 0.68, 1.),
            5 => (0.43, 0., 1., 0.),
            _ => (
                0.32 + 0.68 * wet,
                ramp((wet - 0.48) * 2.),
                0.72 * ramp((wet - 0.24) * 2.),
                ramp((wet - 0.79) * 5.),
            ),
        };
        // Calm follows the same moving rain front with no electrical events.
        let kind = if matches!(mode, 0 | 6 | 4) {
            match temperature {
                1 | 2 => {
                    if rain > 0.78 {
                        8
                    } else {
                        7
                    }
                }
                5 => 9,
                6 => 10,
                _ if mode == 0 && wet > 0.24 && wet < 0.48 && phase.sin() < 0. => 11,
                _ => mode,
            }
        } else {
            mode
        };
        let charge = if mode == 6 || (kind == 9 && mode != 4) {
            0.
        } else {
            charge
        };
        let age = t % 9.;
        let cycle = (t / 9.).floor();
        let distance = 343. + (cycle * 4.13).sin().abs() * 1780.;
        let pulse =
            |start: f32| ramp((age - start) / 0.055) * (1. - ramp((age - start - 0.09) / 0.36));
        let flash = charge * low * (pulse(1.25) + 0.44 * pulse(1.73) + 0.23 * pulse(1.97)).min(1.);
        let arrival = 1.30 + distance / 343.;
        self.thunder = charge * low > 0.45 && age >= arrival && prev % 9. < arrival;
        Air {
            world: [
                temperature as f32,
                density,
                seed,
                if quality > 75 { 3. } else { 1. },
            ],
            event: [
                kind as f32,
                altitude,
                0.,
                if planet::read(|p| p.version >= planet::CUSTOM) {
                    -distance
                } else {
                    distance
                },
            ],
            values: [cover, rain * low, fog * low, flash],
            field: [
                x,
                z,
                t,
                (if quality > 75 { 1. } else { 0.25 })
                    * (if mode == 0 || mode == 6 { -1. } else { 1. }),
            ],
        }
    }
}
#[no_mangle]
unsafe extern "system" fn Java_space_aster_Main_thunder(_: Ptr, _: Ptr) -> i32 {
    STATE.with_borrow(|e| e.weather.thunder as i32)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn palette_is_stable_and_varies_within_families() {
        assert_eq!(palette(planet::HOME, 1), [0.; 4]);
        let mut families = std::collections::HashSet::new();
        let mut pigments = std::collections::HashSet::new();
        for x in 1..=32 {
            let body = planet::Body { x, y: 0, slot: 2 };
            let legacy = (1 + body.seed(1, 5) % 5) as f32;
            assert_eq!(palette(body, 1), [legacy, 0., 0., 0.]);
            let colors = palette(body, 2);
            assert_eq!(colors, palette(body, 2));
            families.insert(colors[0] as i32);
            assert!(colors[1..].iter().all(|v| v.abs() <= 1.));
            pigments.insert(colors.map(f32::to_bits));
        }
        assert_eq!(families.len(), 5);
        assert_eq!(pigments.len(), 32);
    }
    #[test]
    fn calm_keeps_the_front_but_has_no_flash_or_thunder() {
        let mut weather = Weather::default();
        let cam = Camera {
            zoom: 512.,
            ..Default::default()
        };
        weather.tick(&cam, 0., 26, 100);
        let mut peak = 0_f32;
        for _ in 0..7200 {
            let air = weather.tick(&cam, 50., 0, 100);
            assert_eq!(air.values[3], 0.);
            assert!(!weather.thunder && air.field[3] < 0.);
            peak = peak.max(air.values[1]);
        }
        assert!(peak > 0.9);
    }
    #[test]
    fn front_crosses_lagoon_and_thunder_follows_lightning() {
        let mut w = Weather::default();
        let mut camera = Camera {
            zoom: 512.,
            ..Default::default()
        };
        assert_eq!(w.tick(&camera, 0., 6, 100).values[1], 0.);
        w.seconds = 45.;
        assert!(w.tick(&camera, 0., 0, 100).values[1] > 0.9);
        camera.yaw = std::f32::consts::PI / 34.;
        assert_eq!(w.tick(&camera, 0., 0, 100).values[1], 0.);
        w.tick(&camera, 0., 24, 100);
        let mut rolls = 0;
        for i in 1..=120 {
            let state = w.tick(&camera, 50., 0, 55);
            if i == 26 {
                assert!(state.values[3] > 0.9);
            }
            if w.thunder {
                assert!((46..=47).contains(&i));
                rolls += 1;
            }
        }
        assert_eq!(rolls, 1);
        camera.zoom = 1.;
        assert_eq!(w.tick(&camera, 16., 0, 100).values[1], 0.);
    }
}
