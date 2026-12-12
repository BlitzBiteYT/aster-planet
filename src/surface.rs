use super::*;
#[path = "mirror.rs"]
mod mirror;
extern "C" {
    fn glGenBuffers(n: i32, b: *mut u32);
    fn glBindBuffer(k: u32, b: u32);
    fn glBufferData(k: u32, size: isize, data: Ptr, usage: u32);
    fn glEnable(k: u32);
    fn glDisable(k: u32);
    fn glBlendFunc(a: u32, b: u32);
    fn glClear(k: u32);
    fn glDrawElements(mode: u32, n: i32, t: u32, offset: Ptr);
    fn glUniform1f(loc: i32, v: f32);
}
const DEPTH: u32 = 0xb71;
const BLEND: u32 = 0xbe2;
const BUFFER: u32 = 0x8893;
#[derive(Default)]
pub(super) struct Surface {
    land: u32,
    mirror: mirror::Mirror,
    pass: i32,
    land_sun: i32,
    sky_sun: i32,
    grass_sun: i32,
    grass: u32,
    grass_view: i32,
    grass_origin: i32,
    grass_angles: i32,
    grass_time: i32,
    sky: u32,
    buffers: [u32; 3],
    view: i32,
    origin: i32,
    angles: i32,
    morph: i32,
    sky_view: i32,
    sky_angles: i32,
    sky_time: i32,
    land_time: i32,
}
impl Surface {
    pub(super) unsafe fn init(&mut self) -> bool {
        self.land = program(
            concat!(include_str!("heights.glsl"), include_str!("land.vert")),
            include_str!("land.frag"),
        );
        self.sky = program(VERT, include_str!("sky.frag"));
        self.grass = program(
            concat!(include_str!("heights.glsl"), include_str!("grass.vert")),
            include_str!("grass.frag"),
        );
        if self.grass == 0 || self.land == 0 || self.sky == 0 {
            return false;
        }
        let loc = |id, name: &std::ffi::CStr| glGetUniformLocation(id, name.as_ptr().cast());
        if !self.mirror.init() {
            return false;
        }
        self.pass = loc(self.land, c"passInfo");
        self.land_sun = loc(self.land, c"sun");
        self.sky_sun = loc(self.sky, c"sun");
        self.grass_sun = loc(self.grass, c"sun");
        self.view = loc(self.land, c"view");
        self.origin = loc(self.land, c"origin");
        self.angles = loc(self.land, c"angles");
        self.morph = loc(self.land, c"morph");
        self.sky_view = loc(self.sky, c"sky");
        self.sky_angles = loc(self.sky, c"angles");
        self.sky_time = loc(self.sky, c"wind");
        self.land_time = loc(self.land, c"wind");
        glUseProgram(self.grass);
        self.grass_view = loc(self.grass, c"view");
        self.grass_origin = loc(self.grass, c"origin");
        self.grass_angles = loc(self.grass, c"angles");
        self.grass_time = loc(self.grass, c"wind");
        glUniform1i(loc(self.grass, c"isles"), 5);
        glUniform1i(loc(self.grass, c"terrain"), 1);
        glUniform1i(loc(self.grass, c"ridges"), 2);
        glUseProgram(self.sky);
        glUniform1i(loc(self.sky, c"ridges"), 2);
        glUseProgram(self.land);
        material::bind(self.land);
        glUniform1i(loc(self.land, c"isles"), 5);
        glUniform1i(loc(self.land, c"reflection"), 6);
        glUniform1i(loc(self.land, c"terrain"), 1);
        glUniform1i(loc(self.land, c"ridges"), 2);
        glGenBuffers(3, self.buffers.as_mut_ptr());
        for (buffer, n) in self.buffers.iter().zip([96, 160, 64]) {
            let data = grid(n);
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
        &self,
        cam: &Camera,
        w: f32,
        h: f32,
        percent: i32,
        time: f32,
        sun: [f32; 3],
    ) {
        let light = |loc| glUniform3f(loc, sun[0], sun[1], sun[2]);
        let (eye, tilt) = cam.descent();
        let (s, c) = tilt.sin_cos();
        let turn = ((cam.zoom - 17.) / 30.).clamp(0., 1.);
        let heading = (cam.heading + PI).rem_euclid(TAU) - PI;
        let (sn, cs) = (heading * turn).sin_cos();
        let approach = ((cam.zoom - 12.) / 24.).clamp(0., 1.);
        let k = (0.66 - 0.134 * approach) / w.min(h);
        let (x, y) = (w * k, h * k);
        let a = ((cam.zoom - 12.) / 5.).clamp(0., 1.);
        glEnable(DEPTH);
        glUseProgram(self.land);
        let high = percent > 75;
        let n = if high { 160 } else { 96 };
        glUniform4f(self.view, x, y, eye, n as f32);
        use std::f32::consts::*;
        let set_origin = |slot| {
            glUniform4f(
                slot,
                0.5 + cam.yaw / TAU,
                (0.5 + cam.pitch / PI).clamp(0.0005, 0.9995),
                1. / (TAU * 100000. * cam.pitch.cos().max(0.025)),
                1. / (PI * 100000.),
            )
        };
        set_origin(self.origin);
        glUniform4f(self.angles, s, c, sn, cs);
        glUniform1f(self.land_time, time);
        glUniform1f(self.morph, a * a * (3. - 2. * a));
        light(self.land_sun);
        let reflect = eye < 240. && w >= 64.;
        let divisor = if high { 1 } else { 2 };
        if reflect {
            self.mirror.begin(divisor);
            glUniform4f(self.pass, w, h, 1., 0.);
            let size = if high { 96 } else { 64 };
            glUniform4f(self.view, x, y, eye, size as f32);
            glBindBuffer(BUFFER, self.buffers[if high { 0 } else { 2 }]);
            glDrawElements(4, size * size * 6, 0x1403, std::ptr::null_mut());
            self.mirror.finish(w as i32, h as i32);
            glUniform4f(self.view, x, y, eye, n as f32);
        }
        // Keep all work on the window surface contiguous on tile GPUs.
        glClear(0x100);
        glDisable(DEPTH);
        if a >= 1. {
            glUseProgram(self.sky);
            light(self.sky_sun);
            glUniform1f(self.sky_time, time);
            glUniform4f(self.sky_view, w, h, x, y);
            glUniform4f(self.sky_angles, s, c, sn, cs);
            glDrawArrays(4, 0, 3);
        } else {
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
        glBindBuffer(BUFFER, self.buffers[high as usize]);
        glDrawElements(4, n * n * 6, 0x1403, std::ptr::null_mut());
        glDisable(BLEND);
        if eye < 10. {
            glUseProgram(self.grass);
            set_origin(self.grass_origin);
            glUniform4f(self.grass_angles, s, c, sn, cs);
            light(self.grass_sun);
            glUniform1f(self.grass_time, time);
            let blades = if high { 9 } else { 4 };
            glUniform4f(self.grass_view, x, y, eye, blades as f32);
            glDrawArrays(4, 0, 32 * 32 * blades * 3);
        }
    }
}
pub(super) unsafe fn background() {
    glDisable(DEPTH);
}
