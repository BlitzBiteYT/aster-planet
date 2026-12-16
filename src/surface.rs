use super::*;
#[path = "mirror.rs"]
mod mirror;
#[path = "scatter.rs"]
mod scatter;
extern "C" {
    fn glGenBuffers(n: i32, b: *mut u32);
    fn glBindBuffer(k: u32, b: u32);
    fn glBufferData(k: u32, size: isize, data: Ptr, usage: u32);
    fn glEnable(k: u32);
    fn glDisable(k: u32);
    fn glBlendFunc(a: u32, b: u32);
    fn glClear(k: u32);
    fn glDepthFunc(k: u32);
    fn glDepthMask(enabled: u8);
    fn glDrawElements(mode: u32, n: i32, t: u32, offset: Ptr);
    fn glUniform1f(loc: i32, v: f32);
}
const DEPTH: u32 = 0xb71;
const BLEND: u32 = 0xbe2;
const BUFFER: u32 = 0x8893;
#[derive(Default)]
pub(super) struct Surface {
    land: u32,
    motes: u32,
    mote_air: [i32; 5],
    mote_slots: [i32; 5],
    rain: u32,
    rain_size: i32,
    rain_air: [i32; 5],
    land_air: [i32; 5],
    sky_air: [i32; 5],
    mirror: mirror::Mirror,
    pass: i32,
    first_cell: i32,
    land_sun: i32,
    sky_sun: i32,
    system: i32,
    scatter: scatter::Scatter,
    sky: u32,
    buffers: [u32; 2],
    view: i32,
    origin: [i32; 2],
    angles: i32,
    morph: i32,
    sky_view: i32,
    sky_angles: i32,
    sky_time: i32,
    sky_depth: i32,
    land_time: i32,
    shadows: i32,
}
pub(super) use scatter::stream::{resources, Walk};
impl Surface {
    pub(super) fn clear_world(&mut self) {
        self.mirror.reset();
        self.scatter.clear_world();
    }

    pub(super) unsafe fn init(&mut self) -> bool {
        self.land = program(
            grounded!("climate.glsl", "land.vert"),
            concat!(
                "#version 300 es\nprecision highp float;\n",
                include_str!("palette.glsl"),
                include_str!("waterways.glsl"),
                include_str!("land.frag")
            ),
        );
        self.motes = program(grounded!("motes.vert"), include_str!("rain.frag"));
        self.rain = program(include_str!("rain.vert"), include_str!("rain.frag"));
        self.sky = program(
            VERT,
            concat!(
                "#version 300 es\nprecision highp float;\n",
                include_str!("palette.glsl"),
                include_str!("sky.frag")
            ),
        );
        if self.motes == 0
            || self.rain == 0
            || !self.scatter.init()
            || self.land == 0
            || self.sky == 0
        {
            return false;
        }
        let loc = |id, name: &std::ffi::CStr| glGetUniformLocation(id, name.as_ptr().cast());
        if !self.mirror.init() {
            return false;
        }
        self.mote_air = Air::slots(self.motes);
        self.mote_slots =
            [c"view", c"angles", c"sun", c"origin", c"eyeGround"].map(|s| loc(self.motes, s));
        for (name, unit) in [(c"isles", 5), (c"terrain", 1), (c"ridges", 2)] {
            glUniform1i(loc(self.motes, name), unit);
        }
        self.land_air = Air::slots(self.land);
        self.sky_air = Air::slots(self.sky);
        self.rain_air = Air::slots(self.rain);
        self.rain_size = loc(self.rain, c"sky");
        self.pass = loc(self.land, c"passInfo");
        self.first_cell = loc(self.land, c"firstCell");
        self.land_sun = loc(self.land, c"sun");
        self.system = loc(self.sky, c"systemSky");
        self.sky_sun = loc(self.sky, c"sun");
        self.view = loc(self.land, c"view");
        self.origin = [loc(self.land, c"origin"), loc(self.land, c"eyeGround")];
        self.angles = loc(self.land, c"angles");
        self.morph = loc(self.land, c"morph");
        self.sky_view = loc(self.sky, c"sky");
        self.sky_angles = loc(self.sky, c"angles");
        self.sky_depth = loc(self.sky, c"submerged");
        self.sky_time = loc(self.sky, c"wind");
        self.shadows = loc(self.land, c"shadows");
        self.land_time = loc(self.land, c"wind");
        glUseProgram(self.sky);
        glUniform1i(loc(self.sky, c"ridges"), 2);
        glUseProgram(self.land);

        glUniform1i(loc(self.land, c"climateMap"), 3);
        glUniform1i(loc(self.land, c"isles"), 5);
        glUniform1i(loc(self.land, c"reflection"), 6);
        glUniform1i(loc(self.land, c"terrain"), 1);
        glUniform1i(loc(self.land, c"ridges"), 2);
        glGenBuffers(2, self.buffers.as_mut_ptr());
        for (buffer, n) in self.buffers.iter().zip([76, 48]) {
            let data = rings(n, 10);
            glBindBuffer(BUFFER, *buffer);
            glBufferData(
                BUFFER,
                (data.len() * 2) as isize,
                data.as_ptr() as Ptr,
                0x88e4,
            );
        }
        true
    }
    pub(super) unsafe fn draw(
        &mut self,
        cam: &Camera,
        target: &super::display::Frame,
        quality: quality::Quality,
        time: f32,
        sun: [f32; 3],
        air: Air,
        dive: f32,
        framing: cinema::View,
    ) {
        let (w, h) = (target.w as f32, target.h as f32);
        let light = |loc| glUniform3f(loc, sun[0], sun[1], sun[2]);
        let (eye, _) = foundations::view(cam.descent());
        let tilt = framing.tilt;
        let eye = if dive > 0. { -dive } else { eye + framing.bob };
        let (s, c) = tilt.sin_cos();
        let turn = ((cam.zoom - 17.) / 23.).clamp(0., 1.);
        let heading = (cam.heading + PI).rem_euclid(TAU) - PI;
        let (sn, cs) = (heading * turn).sin_cos();
        let k = framing.scale / w.min(h);
        let (x, y) = (w * k, h * k);
        let a = ((cam.zoom - 6.) / 2.).clamp(0., 1.);
        glEnable(DEPTH);
        glUseProgram(self.land);
        let high = quality.reflections == 3;
        // Both quality tiers draw the same terrain. Trim only the outer
        // layers when they lie beyond the horizon.
        let levels = if eye > 8000. {
            10
        } else if eye > 1200. {
            9
        } else {
            8
        };
        let count = |n: i32, l: i32| 6 * n * n + (l - 1) * 6 * (n * n * 3 / 4);
        // Drop only subpixel center rings in the high, downward view.
        // Doubling the first cell while removing a ring retains the same
        // world grid in all outer rings and the same horizon coverage.
        let mut cell = 4.8828125;
        let mut levels = levels;
        while eye > 7300. && levels > 7 && cell < 0.35 * eye * 2. * k {
            cell *= 2.;
            levels -= 1;
        }
        glUniform1f(self.first_cell, cell);
        let n = 76;
        glUniform4f(self.view, x, y, eye, n as f32);
        use std::f32::consts::*;
        // Sample once per frame instead of once per terrain, animal and
        // plant vertex. Match metres(origin.xy), including UV rounding.
        let u = 0.5 + cam.yaw / TAU;
        let v = (0.5 + cam.pitch / PI).clamp(0., 1.);
        let east = (u - 0.5) * 628318.53;
        let north = (v - 0.5) * 314159.27;
        let channel = (0. ..=1760.).contains(&east) && (1280. ..=2820.).contains(&north);
        let ground = if dive == 0. && east * east + north * north < 6800. * 6800. && !channel {
            audio_height(east, north).max(0.)
        } else {
            -1.
        };
        let set_origin = |[slot, height]: [i32; 2]| {
            glUniform1f(height, ground);
            glUniform4f(
                slot,
                u,
                v,
                1. / (TAU * 100000. * cam.pitch.cos().max(0.025)),
                1. / (PI * 100000.),
            )
        };
        set_origin(self.origin);
        glUniform4f(self.angles, s, c, sn, cs);
        air.bind(self.land_air);
        glUniform1i(self.shadows, quality.shadows);
        glUniform1f(self.land_time, time);
        glUniform1f(self.morph, a * a * (3. - 2. * a));
        light(self.land_sun);
        let reflect = quality.reflections > 1
            && dive == 0.
            && eye < 240.
            && w >= 64.
            && self.mirror.visible(cam, eye);
        let divisor = if high { 1 } else { 2 };
        if reflect
            && self.mirror.refresh(mirror::Sample {
                camera: *cam,
                framing: [framing.scale, tilt, eye],
                size: [target.w, target.h],
                shadows: quality.shadows,
                divisor,
                sun,
                air,
                time,
            })
        {
            self.mirror.begin(divisor);
            glUniform4f(self.pass, w, h, 1., 0.);
            let size = 48;
            glUniform4f(self.view, x, y, eye, size as f32);
            glBindBuffer(BUFFER, self.buffers[1]);
            glDrawElements(4, count(size, 9), 0x1403, std::ptr::null_mut());
            if high && planet::home() {
                self.scatter.islands.draw(
                    cam,
                    [x, y, eye, 0.],
                    [s, c, sn, cs],
                    sun,
                    air,
                    time,
                    scatter::Pass::Mirror,
                    set_origin,
                );
                glUseProgram(self.land);
            }
            self.mirror.finish(target.w, target.h, target.fb);
            glUniform4f(self.view, x, y, eye, n as f32);
        }
        // Keep all work on the window surface contiguous on tile GPUs.
        glClear(0x100);
        if a < 1. {
            glEnable(BLEND);
            glBlendFunc(0x302, 0x303);
        }
        glEnable(DEPTH);
        glUseProgram(self.land);
        glUniform4f(
            self.pass,
            w,
            h,
            if high { 0. } else { -1. },
            if reflect {
                ((240. - eye) / 125.).clamp(0., 1.)
            } else {
                0.
            },
        );
        glBindBuffer(BUFFER, self.buffers[0]);
        glDrawElements(4, count(n, levels), 0x1403, std::ptr::null_mut());
        glDisable(BLEND);
        // Fill sky behind land before blending contact patches near a silhouette.
        // Otherwise transparent fan edges can read stale pixels from the last view.
        if a >= 1. {
            glDepthFunc(0x0203); // LEQUAL
            glUseProgram(self.sky);
            air.bind(self.sky_air);
            light(self.sky_sun);
            let [hue, plane, slot] = system_sky();
            glUniform3f(self.system, hue, plane, slot);
            glUniform1f(self.sky_time, time);
            glUniform1f(self.sky_depth, dive);
            glUniform4f(self.sky_view, w, h, x, y);
            glUniform4f(self.sky_angles, s, c, sn, cs);
            glDrawArrays(4, 0, 3);
            glDepthFunc(0x0201); // LESS
        }
        if dive == 0. {
            self.scatter.draw(
                cam,
                [x, y, eye, 0.],
                quality.detail,
                [s, c, sn, cs],
                sun,
                time,
                air,
                set_origin,
            );
        }
        if planet::home() && dive == 0. && eye < 7300. {
            glDepthMask(0);
            glEnable(BLEND);
            glBlendFunc(0x302, 0x303);
            self.scatter.islands.draw(
                cam,
                [x, y, eye, 0.],
                [s, c, sn, cs],
                sun,
                air,
                time,
                scatter::Pass::Spray,
                set_origin,
            );
            glDisable(BLEND);
            glDepthMask(1);
        }
        if dive == 0. && eye < 120. && air.values[1] < 0.45 && ground >= 0.1 {
            glEnable(DEPTH);
            glDepthMask(0);
            glEnable(BLEND);
            glBlendFunc(0x302, 0x303);
            glUseProgram(self.motes);
            let mut motes = air;
            motes.field[2] = time * 500.;
            motes.bind(self.mote_air);
            let [v, angles, solar, uv, height] = self.mote_slots;
            set_origin([uv, height]);
            light(solar);
            glUniform4f(v, x, y, eye, 0.);
            glUniform4f(angles, s, c, sn, cs);
            glDrawArrays(4, 0, 3 * [0, 64, 155, 264, 422][air.world[3] as usize]);
            glDisable(BLEND);
            glDepthMask(1);
        }
        if dive == 0. && air.values[1] > 0.01 {
            glDisable(DEPTH);
            glEnable(BLEND);
            glBlendFunc(0x302, 0x303);
            glUseProgram(self.rain);
            air.bind(self.rain_air);
            glUniform4f(self.rain_size, w, h, 0., 0.);
            glDrawArrays(4, 0, 3 * if quality.clouds { 1152 } else { 512 });
            glDisable(BLEND);
            glEnable(DEPTH);
        }
    }
}
pub(super) unsafe fn clear_depth() {
    glClear(0x100);
}
pub(super) unsafe fn background() {
    glDisable(DEPTH);
}

pub(super) use scatter::stream::height_at as audio_height;
