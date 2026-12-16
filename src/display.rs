// Window buffers can change asynchronously after SurfaceHolder.setFixedSize.
// Keep adaptive scaling on the GL thread, including the first frame of a new tier.
use super::*;
const TEX: u32 = 0x0de1;
const FB: u32 = 0x8d40;
const COLOR: u32 = 0x8ce0;
const DEPTH: u32 = 0x8d00;
extern "C" {
    fn glDeleteTextures(n: i32, ids: *const u32);
    fn glFramebufferTexture2D(target: u32, attachment: u32, kind: u32, texture: u32, level: i32);
    fn glEnable(cap: u32);
    fn glDisable(cap: u32);
    fn glIsEnabled(cap: u32) -> u8;
    fn glDeleteFramebuffers(n: i32, ids: *const u32);
    fn glGetIntegerv(name: u32, value: *mut i32);
    fn glGenFramebuffers(n: i32, ids: *mut u32);
    fn glBindFramebuffer(target: u32, id: u32);
    fn glCheckFramebufferStatus(target: u32) -> u32;
    fn glInvalidateFramebuffer(target: u32, n: i32, attachments: *const u32);
    fn glBlitFramebuffer(
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        dx: i32,
        dy: i32,
        dw: i32,
        dh: i32,
        mask: u32,
        filter: u32,
    );
}

pub(super) unsafe fn discard_depth() {
    glInvalidateFramebuffer(FB, 1, &DEPTH);
}

#[derive(Default)]
pub(super) struct Display {
    textures: [u32; 3],
    passes: [u32; 2],
    slots: [[i32; 6]; 2],
    sharp: bool,
    fb: [u32; 2],
    window: (i32, i32),
    extent: (i32, i32),
    ready: bool,
}
pub(super) struct Frame {
    pub fb: u32,
    pub w: i32,
    pub h: i32,
    percent: i32,
}
impl Display {
    pub fn filter(&mut self, on: bool) {
        self.sharp = on;
    }
    unsafe fn init(&mut self) {
        self.passes = [
            program(include_str!("radiance.vert"), include_str!("radiance.frag")),
            program(VERT, include_str!("upscale.frag")),
        ];
        for (k, id) in self.passes.into_iter().enumerate() {
            if id == 0 {
                continue;
            }
            glUseProgram(id);
            let loc = |name: &std::ffi::CStr| glGetUniformLocation(id, name.as_ptr().cast());
            for (i, name) in [c"scene", c"depthMap", c"lightMap"].into_iter().enumerate() {
                glUniform1i(loc(name), 9 + i as i32);
            }
            self.slots[k] = [c"sizes", c"extent", c"solar", c"lens", c"film", c"weather"].map(loc);
        }
    }
    unsafe fn allocate(&mut self, w: i32, h: i32, factor: i32) {
        self.free_targets();
        self.window = (w, h);
        let (tw, th) = (w * factor, h * factor);
        self.extent = (tw, th);
        glGenFramebuffers(2, self.fb.as_mut_ptr());
        glGenTextures(3, self.textures.as_mut_ptr());
        for i in 0..3 {
            glBindFramebuffer(FB, self.fb[if i == 2 { 1 } else { 0 }]);
            glActiveTexture(0x84c9 + i as u32);
            glBindTexture(TEX, self.textures[i]);
            let filter = if i == 1 { 0x2600 } else { 0x2601 };
            for (key, value) in [
                (0x2800, filter),
                (0x2801, filter),
                (0x2802, 0x812f),
                (0x2803, 0x812f),
            ] {
                glTexParameteri(TEX, key, value);
            }
            let (x, y) = if i == 2 {
                ((w + 3) / 4, (h + 3) / 4)
            } else {
                (tw, th)
            };
            let (internal, format, kind, point) = if i == 1 {
                (0x81a5, 0x1902, 0x1403, DEPTH)
            } else {
                (0x8058, 0x1908, 0x1401, COLOR)
            };
            glTexImage2D(TEX, 0, internal, x, y, 0, format, kind, std::ptr::null());
            glFramebufferTexture2D(FB, point, TEX, self.textures[i], 0);
            if i != 0 && glCheckFramebufferStatus(FB) != 0x8cd5 {
                break;
            }
            self.ready = i == 2;
        }
        if glGetError() != 0 {
            self.ready = false;
        }
        glBindFramebuffer(FB, 0);
    }
    pub unsafe fn begin(&mut self, w: i32, h: i32, mut percent: i32, post: bool) -> Frame {
        let direct = Frame {
            fb: 0,
            w,
            h,
            percent: 100,
        };
        if percent == 100 && !post {
            return direct;
        }
        if self.passes == [0, 0] {
            self.init();
        }
        if self.passes.contains(&0) {
            return direct;
        }
        let mut factor = (percent / 100).max(1);
        if factor > 1 {
            let mut max = 0;
            glGetIntegerv(0x0d33, &mut max);
            if w.max(h) > max / factor
                || i64::from(w) * i64::from(h) * i64::from(factor * factor) > 10_400_000
            {
                factor = 1;
                percent = 100;
            }
        }
        if self.extent != (w * factor, h * factor) || self.window != (w, h) {
            self.allocate(w, h, factor);
            if !self.ready && factor > 1 {
                self.allocate(w, h, 1);
                percent = 100;
            }
        }
        if !self.ready {
            return direct;
        }
        glBindFramebuffer(FB, self.fb[0]);
        let scale = |n: i32| ((n * percent + 50) / 100).max(1);
        Frame {
            fb: self.fb[0],
            w: scale(w),
            h: scale(h),
            percent,
        }
    }
    pub unsafe fn free_targets(&mut self) {
        if self.fb[0] != 0 {
            glDeleteFramebuffers(2, self.fb.as_ptr());
            glDeleteTextures(3, self.textures.as_ptr());
            self.fb = [0; 2];
            self.extent = (0, 0);
            self.ready = false;
        }
    }
    pub unsafe fn present(
        &self,
        frame: &Frame,
        view: cinema::View,
        air: Air,
        lens: cinema::Lens,
        sun: f32,
        post: bool,
    ) -> i32 {
        if frame.fb == 0 {
            return 100;
        }
        let (w, h) = self.window;
        let sharp = self.sharp && frame.percent < 100;
        if !post && !sharp {
            discard_depth();
            glBindFramebuffer(0x8ca9, 0);
            glBlitFramebuffer(0, 0, frame.w, frame.h, 0, 0, w, h, 0x4000, 0x2601);
            glBindFramebuffer(FB, 0);
            return frame.percent;
        }
        let depth = glIsEnabled(0x0b71) != 0;
        glDisable(0x0b71);
        glDisable(0x0be2);
        let (lw, lh) = ((w + 3) / 4, (h + 3) / 4);
        for i in 0..2 {
            if i == 0 && !post {
                continue;
            }
            glBindFramebuffer(FB, if i == 0 { self.fb[1] } else { 0 });
            for j in 0..(2 + i) {
                glActiveTexture(0x84c9 + j as u32);
                glBindTexture(TEX, self.textures[j]);
            }
            glUseProgram(self.passes[i]);
            let [sizes, extent, solar, params, film, weather] = self.slots[i];
            glUniform4f(sizes, frame.w as f32, frame.h as f32, w as f32, h as f32);
            glUniform4f(
                extent,
                self.extent.0 as f32,
                self.extent.1 as f32,
                lw as f32,
                lh as f32,
            );
            glUniform4f(
                solar,
                view.sun[0],
                view.sun[1],
                sun,
                if post { air.world[3] } else { 0. },
            );
            glUniform4f(
                params,
                lens.exposure,
                lens.warmth,
                lens.bloom,
                lens.grade as f32,
            );
            glUniform4f(
                film,
                lens.focus,
                view.near,
                lens.aspect,
                if sharp { 1. } else { 0. },
            );
            glUniform4f(weather, air.world[0], air.field[2], air.event[1], 0.);
            if i == 0 {
                glViewport(0, 0, lw, lh);
            } else {
                glViewport(0, 0, w, h);
            }
            glDrawArrays(4, 0, 3);
        }
        glViewport(0, 0, frame.w, frame.h);
        if depth {
            glEnable(0x0b71);
        }
        frame.percent
    }
}
