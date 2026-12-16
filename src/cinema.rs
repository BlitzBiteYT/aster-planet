use super::*;
use std::f32::consts::{PI, TAU};

// Controls are snapshots from Android. Keep the camera pose and solar clock
// independent of the lens so leaving Photo restores the gameplay framing.
#[derive(Clone, Copy)]
pub(super) struct Lens {
    pub fov: f32,
    pub azimuth: f32,
    pub focus: f32,
    pub aspect: f32,
    pub exposure: f32,
    pub warmth: f32,
    pub bloom: f32,
    pub grade: i32,
    pub bob: bool,
    pub smooth: bool,
    pub cruise: bool,
    pub slow: bool,
    pub elevation: f32,
}
#[derive(Default)]
pub(super) struct Rig {
    pub lens: Lens,
    pending: [f32; 2],
    pub stride: f32,
    pub steps: i32,
    pub kind: i32,
}
impl Rig {
    pub fn input(
        &mut self,
        cam: &mut Camera,
        walk: &mut surface::Walk,
        x: f32,
        y: f32,
        zoom: f32,
        ms: f32,
        clock: f32,
    ) {
        let mut delta = [x, y];
        if self.lens.cruise && ms > 0. {
            walk.active = false;
            let dt = ms.min(50.) * 0.001;
            let wave = (clock * TAU * 9.).sin();
            delta = [-0.037 * wave * dt, 0.145 * dt];
        } else if self.lens.smooth && !walk.active && ms > 0. {
            let decay = (-ms / 85.).exp();
            for (v, p) in delta.iter_mut().zip(&mut self.pending) {
                *p += *v;
                let rest = if p.abs() < 0.00002 { 0. } else { *p * decay };
                *v = *p - rest;
                *p = rest;
            }
        } else {
            self.pending = [0.; 2];
        }
        if self.lens.slow {
            delta[0] *= 0.23;
            delta[1] *= 0.23;
        }
        let previous = *cam;
        walk.input(cam, delta[0], delta[1], zoom);
        if walk.active {
            self.record(previous, *cam);
        }
    }
    pub fn record(&mut self, previous: Camera, cam: Camera) {
        let dx = (cam.yaw - previous.yaw) * cam.pitch.cos();
        let meters = (dx.hypot(cam.pitch - previous.pitch) * 100000.).min(6.);
        self.stride += meters;
        if self.stride >= 0.82 {
            self.stride %= 0.82;
            self.steps = self.steps.wrapping_add(1);
        }
    }
    pub fn clear(&mut self) {
        self.pending = [0.; 2];
        self.stride = 0.;
    }
}
// Project the solar disc with the same FoV, tilt and heading as terrain.
#[derive(Clone, Copy)]
pub(super) struct View {
    pub scale: f32,
    pub tilt: f32,
    pub bob: f32,
    pub sun: [f32; 2],
    pub near: f32,
}
impl View {
    pub fn new(cam: &Camera, rig: &Rig, walking: bool, w: i32, h: i32, sun: [f32; 3]) -> Self {
        let lens = rig.lens;
        let (eye, tilt) = foundations::view(cam.descent());
        let approach = ((cam.zoom - 12.) / 24.).clamp(0., 1.);
        let tilt = tilt - lens.elevation * approach;
        let f = if foundations::building() || lens.fov == 0. {
            0.526
        } else {
            (lens.fov * PI / 360.).tan()
        };
        let nadir = 100000. / (2. * 0.413 * 12. * 18344.);
        let scale = nadir + (f - nadir) * approach;
        let bob = if walking && lens.bob {
            0.045 * (TAU * rig.stride / 0.82).sin()
        } else {
            0.
        };
        let (s, c) = tilt.sin_cos();
        let turn = ((cam.zoom - 17.) / 23.).clamp(0., 1.);
        let (sn, cs) = (((cam.heading + PI).rem_euclid(TAU) - PI) * turn).sin_cos();
        let z = sun[0] * sn + sun[2] * cs;
        let depth = z * c - sun[1] * s;
        let k = 0.5 * w.min(h) as f32 / (scale * depth.max(0.001));
        let sun = if depth < 0.1 || cam.zoom < 20. {
            [-5.; 2]
        } else {
            [
                0.5 + k * (sun[0] * cs - sun[2] * sn) / w as f32,
                0.5 + k * (z * s + sun[1] * c) / h as f32,
            ]
        };
        Self {
            scale,
            tilt,
            bob,
            sun,
            near: (eye * 0.022).max(0.24),
        }
    }
}

#[no_mangle]
extern "system" fn Java_space_aster_Main_lens(
    _: Ptr,
    _: Ptr,
    fov: i32,
    azimuth: i32,
    tilt: i32,
    exposure: i32,
    warmth: i32,
    bloom: i32,
    focus: i32,
    grade: i32,
    ratio: i32,
    flags: i32,
) {
    STATE.with_borrow_mut(|e| {
        e.rig.lens = Lens {
            fov: if fov == 0 {
                0.
            } else {
                fov.clamp(20, 100) as f32
            },
            azimuth: (azimuth.clamp(-180, 180) as f32).to_radians(),
            elevation: (tilt.clamp(-35, 35) as f32).to_radians(),
            exposure: exposure.clamp(0, 200) as f32 * 0.01,
            warmth: warmth.clamp(-100, 100) as f32 * 0.01,
            bloom: bloom.clamp(0, 200) as f32 * 0.01,
            focus: focus.clamp(0, 300) as f32,
            grade: grade.clamp(0, 4),
            aspect: [0., 16. / 9., 21. / 9., 1.][ratio.clamp(0, 3) as usize],
            bob: flags & 1 != 0,
            smooth: flags & 2 != 0,
            cruise: flags & 4 != 0,
            slow: flags & 8 != 0,
        }
    });
}
#[no_mangle]
extern "system" fn Java_space_aster_Main_clock(_: Ptr, _: Ptr, minute: i32) {
    STATE.with_borrow_mut(|e| e.solar.phase = (minute.clamp(0, 1439) as f32 / 1440. + 0.5).fract());
}

// Search ridges around the camera, rewarding an open foreground, a broken
// skyline and water in the middle distance. No generation or cache writes.
#[no_mangle]
extern "system" fn Java_space_aster_Main_vista(_: Ptr, _: Ptr) {
    STATE.with_borrow_mut(|e| {
        if let Some(cam) = lookout(e.cam, None) {
            e.cam = cam;
        } else {
            e.cam.zoom = 110.;
        }
        e.walk.active = false;
        e.rig.clear();
    });
}

// A tablet preview must never move the camera or consume a travel request.
pub(super) fn lookout(origin: Camera, toward: Option<f32>) -> Option<Camera> {
    let mut best = f32::NEG_INFINITY;
    let mut selected = None;
    let height = |cam: Camera| surface::audio_height(cam.yaw * 100000., cam.pitch * 100000.);
    let offset = |mut cam: Camera, angle: f32, d: f32| {
        let (s, c) = angle.sin_cos();
        cam.translate(s * d / 100000., c * d / 100000.);
        cam
    };
    for i in 0..24 {
        let mut cam = offset(origin, i as f32 * 2.4, 38. + i as f32 * 31.);
        let ground = height(cam);
        if ground < 0.2 {
            continue;
        }
        for j in 0..10 {
            let heading = toward.unwrap_or(0.) + j as f32 * TAU / 10.;
            let mut score = ground.min(500.) * 0.05;
            let mut horizon = [-1f32; 3];
            for (k, edge) in horizon.iter_mut().enumerate() {
                let dir = heading + (k as f32 - 1.) * 0.46;
                for d in [25., 105., 340., 910., 1750.] {
                    let point = offset(cam, dir, d);
                    let h = height(point);
                    let slope = (h.max(0.) - ground - 12.) / d;
                    if slope > *edge {
                        if h <= 0. {
                            score += 4.;
                        }
                        if planet::home()
                            && crate::river::bank(point.yaw * 100000., point.pitch * 100000.).abs()
                                < 30.
                        {
                            score += 9.;
                        }
                        *edge = slope;
                    }
                    if d < 110. {
                        score -= 35. * slope.max(0.);
                    }
                }
            }
            score +=
                ((horizon[0] - horizon[1]).abs() + (horizon[2] - horizon[1]).abs()).min(0.6) * 32.;
            if let Some(sun) = toward {
                // Prefer a clear solar disc above the centre of the horizon.
                score += 38. * (heading - sun).cos() - 100. * horizon[1].clamp(0., 0.7);
            }
            if score > best {
                best = score;
                cam.heading = if toward.is_some() {
                    heading.rem_euclid(TAU)
                } else {
                    heading
                };
                cam.zoom = 244.;
                selected = Some(cam);
            }
        }
    }
    selected
}
impl Default for Lens {
    fn default() -> Self {
        Self {
            fov: 0.,
            azimuth: 0.,
            elevation: 0.,
            focus: 0.,
            aspect: 0.,
            exposure: 0.,
            warmth: 0.,
            bloom: 1.,
            grade: 0,
            bob: false,
            smooth: false,
            cruise: false,
            slow: false,
        }
    }
}
