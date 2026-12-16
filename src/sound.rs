// One mix per listener, sampled at 10 Hz by Android. No native audio thread.
// Weights are distances in world space, so a camera turn only changes pan.
use super::*;
use crate::world::drainage::{OUTLET, PLUNGE, ROWS, STEP};

fn falloff(d: f32, r: f32) -> f32 {
    1. / (1. + (d / r).powi(2))
}
fn mix(cam: &Camera, rain: f32) -> [f32; 8] {
    let (x, z) = (cam.yaw * 100000., cam.pitch * 100000.);
    let (s, c) = cam.heading.sin_cos();
    let height = cam.descent().0;
    let atten = falloff(height, 165.);
    let dist = |a: f32, b: f32| (a - x).hypot(b - z);
    let pan = |a: f32, b: f32| 0.5 + 0.46 * ((a - x) * c - (b - z) * s) / dist(a, b).max(3.);
    let mut river = 0_f32;
    let mut river_pan = 0.5;
    let mut source = |a, b, gain| {
        if gain > river {
            river = gain;
            river_pan = pan(a, b);
        }
    };
    if planet::home() {
        for [a, b] in PLUNGE {
            source(a, b, falloff(dist(a, b), 177.));
        }
        if dist(840., 2010.) < 2400. {
            for row in 25..ROWS {
                let b = OUTLET + STEP * row as f32;
                let [a, _, width, speed] = river::section(b);
                source(
                    a,
                    b,
                    (0.75 + 0.25 * speed) * falloff((dist(a, b) - width).max(0.), 68.),
                );
            }
        }
    }
    let near = |a, b, r| falloff(dist(a, b), r);
    let mut shore = 0_f32;
    let mut side = 0.;
    let mut weight = 0.;
    if height < 900. {
        // Sample the coast in eight directions. Continue to hear surf when
        // wading just off shore, and suppress it in the ice and lava basins.
        let above = surface::audio_height(x, z) > 0.;
        for j in 0..8 {
            let (sn, cs) = (std::f32::consts::FRAC_PI_4 * j as f32).sin_cos();
            for r in [4., 10., 22., 48., 96., 180.] {
                let a = x + sn * r;
                let b = z + cs * r;
                if (surface::audio_height(a, b) > 0.) != above {
                    let gain = falloff(r, 41.);
                    shore = shore.max(gain);
                    weight += gain;
                    side += gain * pan(a, b);
                    break;
                }
            }
        }
    }
    if !planet::home() {
        let kind = planet::read(|p| p.biome());
        return [
            shore * atten,
            0.,
            if kind <= 1 || kind >= 6 {
                atten * 0.73
            } else {
                0.
            },
            if kind == 4 { atten * 0.86 } else { 0. },
            rain,
            0.72 * falloff(height, 450.),
            if weight > 0. { side / weight } else { 0.5 },
            0.5,
        ];
    }
    let ice = near(5655., 3230., 430.);
    let fire = near(4893., -1251., 510.);
    let grove = near(-5400., 2880., 460.)
        .max(near(0., -104., 80.))
        .max(near(897., 1710., 280.));
    let lodge = river::LODGES
        .into_iter()
        .map(|[a, b, _]| near(a, b, 72.))
        .fold(0., f32::max);
    let chime = ice.max(lodge).max(near(3410., -4984., 50.));
    let wind = near(-3840., -3570., 520.)
        .max(near(720., -4380., 530.))
        .max(fire);
    [
        shore * atten * (1. - ice.max(fire)),
        river * atten,
        grove * atten,
        chime * atten,
        rain,
        (0.23 + 0.7 * wind) * falloff(height, 450.),
        if weight > 0. { side / weight } else { 0.5 },
        river_pan,
    ]
}

#[no_mangle]
unsafe extern "system" fn Java_space_aster_Main_soundscape(_: Ptr, _: Ptr) -> i64 {
    STATE.with_borrow(|e| {
        i64::from_le_bytes(mix(&e.cam, e.rain).map(|v| (255. * v.clamp(0., 1.)).round() as u8))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn water_direction_and_distance() {
        let mut cam = Camera {
            zoom: 512.,
            ..Default::default()
        };
        let beach = mix(&cam, 0.);
        assert!(beach[0] > 0.65 && beach[1] > 0.);
        let [x, _, width, _] = river::section(1640.);
        cam.yaw = (x - width - 6.) / 100000.;
        cam.pitch = 0.0164;
        let west = mix(&cam, 0.);
        assert!(west[1] > beach[1] && west[7] > 0.8);
        cam.heading = std::f32::consts::PI;
        let back = mix(&cam, 0.);
        assert_eq!(west[1], back[1]);
        assert!(back[7] < 0.2);
        cam.zoom = 1.;
        assert!(mix(&cam, 0.)[..6].iter().all(|v| *v < 0.001));
    }
}

// Keep the original eight mixer channels stable for existing clients.
// Extra audio cues are polled with the mix at 10 Hz, never per vertex.
#[no_mangle]
extern "system" fn Java_space_aster_Main_acoustics(_: Ptr, _: Ptr) -> i64 {
    STATE.with_borrow(|e| {
        let (x, z) = (e.cam.yaw * 100000., e.cam.pitch * 100000.);
        let h = surface::audio_height(x, z);
        let eye = e.cam.descent().0;
        let (temp, cover) = planet::read(|p| {
            let temp = if p.version >= planet::CUSTOM {
                planet::temperature(p.version)
            } else if p.body == planet::HOME {
                if (x - 5655.).hypot(z - 3230.) < 510. {
                    1
                } else {
                    3
                }
            } else {
                [4, 2, 4, 5, 1, 6, 3, 3][p.biome() as usize]
            };
            let cover = if p.version >= 2 {
                planet::cover(p.version, world::woodland(x, z, p.plants))
            } else {
                falloff((x + 5400.).hypot(z - 2880.), 340.).max(falloff(x.hypot(z + 104.), 64.))
            };
            (temp, cover * falloff(eye, 24.))
        });
        let slope = (surface::audio_height(x + 2., z) - h).abs();
        let material = if temp < 3 || h > 760. {
            1
        } else if temp == 6 || slope > 0.55 {
            3
        } else if h < 6. || temp == 5 {
            2
        } else {
            0
        };
        let sun = e.solar.sun()[1];
        let score = if e.cam.zoom < 6. {
            0.44
        } else {
            0.51 * falloff(sun, 0.17)
        };
        let byte = |x: f32| (x.clamp(0., 1.) * 255.) as u8;
        i64::from_le_bytes([
            e.rig.steps as u8,
            material,
            byte(score),
            byte(cover * 1.8),
            e.rig.kind as u8,
            byte(0.5 - sun * 2.),
            temp as u8,
            byte((eye / 1900.).min(1.) * falloff(eye, 4800.)),
        ])
    })
}
