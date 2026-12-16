// Read-only GL-thread queries for the field tablet. No borrowed world or
// mutable camera crosses the JNI boundary.
use super::*;
const NONE: i64 = i64::MIN;

fn pack(kind: i32, x: f32, z: f32) -> i64 {
    let angle = |a: f32| ((a * 1e7).round() as i64) & 0x0fff_ffff;
    (i64::from(kind) << 56) | (angle(x) << 28) | angle(z)
}

#[no_mangle]
extern "system" fn Java_space_aster_Main_survey(_: Ptr, _: Ptr, filter: i32) -> i64 {
    STATE.with_borrow(|e| {
        if e.cam.zoom <= 12. {
            return NONE;
        }
        if filter == 8 || filter == 9 {
            let phase = if filter == 8 { 0.77 } else { 0.23 };
            let [x, _, z] = Solar { phase }.sun();
            return cinema::lookout(e.cam, Some(x.atan2(z))).map_or(NONE, |p| {
                // Heading in 3-degree steps fits the remaining seven bits.
                pack((p.heading.to_degrees() / 3.).round() as i32, p.yaw, p.pitch)
            });
        }
        if !(1..=7).contains(&filter) {
            return NONE;
        }
        foundations::read(|g| {
            if !g.active && filter >= 4 && filter != 6 {
                return NONE;
            }
            g.locate(filter, [e.cam.yaw * 1e5, e.cam.pitch * 1e5])
                .map_or(NONE, |t| pack(t.kind as i32, t.at[0] / 1e5, t.at[1] / 1e5))
        })
    })
}

#[no_mangle]
extern "system" fn Java_space_aster_Main_conditions(_: Ptr, _: Ptr, seconds: i32) -> i64 {
    STATE.with_borrow(|e| {
        let mut sample = weather::Weather {
            mode: e.weather.mode,
            seconds: e.weather.seconds + seconds.clamp(0, 90) as f32,
            thunder: false,
        };
        let air = sample.tick(&e.cam, 0., 0, 55);
        let [cloud, rain, fog, _] = air.values;
        let kind = air.event[0] as i64;
        let sky = if air.field[3] >= 0. {
            kind
        } else if rain > 0.04 {
            if kind >= 7 {
                kind
            } else if rain > 0.8 && e.weather.mode != 6 {
                4
            } else {
                3
            }
        } else if kind == 11 {
            11
        } else if fog > 0.45 {
            5
        } else if cloud > 0.55 {
            2
        } else {
            1
        };
        let temp = planet::read(|p| {
            if p.body == planet::HOME {
                24
            } else {
                [26, 11, 31, 38, -8, 42, 19, 21][p.biome() as usize]
            }
        });
        let height = surface::audio_height(e.cam.yaw * 1e5, e.cam.pitch * 1e5);
        let c = temp - (rain * 7. + height.max(0.) * 0.006).round() as i64;
        sky | ((c & 255) << 8) | ((air.world[0] as i64) << 16) | ((e.cam.zoom <= 12.) as i64) << 24
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn signed_angles() {
        for n in [-3.14159, -1.5, -0.00004, 0., 3.14159] {
            let v = pack(120, n, -n);
            assert_eq!(v >> 56, 120);
            assert!(((v << 8 >> 36) as f32 / 1e7 - n).abs() < 0.000001);
            assert!(((v << 36 >> 36) as f32 / 1e7 + n).abs() < 0.000001);
        }
    }
}
