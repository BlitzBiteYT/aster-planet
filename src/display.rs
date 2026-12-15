// Window buffers can change asynchronously after SurfaceHolder.setFixedSize.
// Keep adaptive scaling on the GL thread, including the first frame of a new tier.
use super::*;
const TEX: u32 = 0x0de1;
const FB: u32 = 0x8d40;
const RB: u32 = 0x8d41;
const COLOR: u32 = 0x8ce0;
const DEPTH: u32 = 0x8d00;
extern "C" {
    fn glDeleteTextures(n: i32, ids: *const u32);
    fn glFramebufferTexture2D(target: u32, attachment: u32, kind: u32, texture: u32, level: i32);
    fn glEnable(cap: u32);
    fn glDisable(cap: u32);
    fn glIsEnabled(cap: u32) -> u8;
    fn glDeleteFramebuffers(n: i32, ids: *const u32);
    fn glDeleteRenderbuffers(n: i32, ids: *const u32);
    fn glGetIntegerv(name: u32, value: *mut i32);
    fn glGenFramebuffers(n: i32, ids: *mut u32);
    fn glBindFramebuffer(target: u32, id: u32);
    fn glGenRenderbuffers(n: i32, ids: *mut u32);
    fn glBindRenderbuffer(target: u32, id: u32);
    fn glRenderbufferStorage(target: u32, format: u32, width: i32, height: i32);
    fn glFramebufferRenderbuffer(target: u32, attachment: u32, kind: u32, id: u32);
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
    texture: u32,
    filter: u32,
    sizes: i32,
    sharp: bool,
    fb: u32,
    buffers: [u32; 2],
    window: (i32, i32),
    ready: bool,
}
pub(super) struct Frame {
    pub fb: u32,
    pub w: i32,
    pub h: i32,
    percent: i32,
}
impl Display {
    pub unsafe fn filter(&mut self, enabled: bool) {
        if enabled && self.filter == 0 {
            self.filter = program(VERT, include_str!("upscale.frag"));
            if self.filter != 0 {
                glUseProgram(self.filter);
                glUniform1i(
                    glGetUniformLocation(self.filter, c"scene".as_ptr().cast()),
                    9,
                );
                self.sizes = glGetUniformLocation(self.filter, c"sizes".as_ptr().cast());
            }
        }
        let next = enabled && self.filter != 0;
        if next != self.sharp {
            self.sharp = next;
            self.free_targets();
        }
    }
    pub unsafe fn begin(&mut self, w: i32, h: i32, percent: i32) -> Frame {
        let direct = Frame {
            fb: 0,
            w,
            h,
            percent: 100,
        };
        if percent == 100 {
            return direct;
        }
        // 2x is used only with a fresh one-shot display. Limit extra
        // RGBA8 + D16 storage to about 60 MiB and check hardware limits.
        let factor = if percent == 200 {
            let mut max = 0;
            glGetIntegerv(0x84e8, &mut max);
            if w.max(h) > max / 2 || i64::from(w) * i64::from(h) > 2_600_000 {
                return direct;
            }
            2
        } else {
            1
        };
        if self.fb == 0 {
            glGenFramebuffers(1, &mut self.fb);
            glGenRenderbuffers(2, self.buffers.as_mut_ptr());
        }
        glBindFramebuffer(FB, self.fb);
        if self.window != (w, h) {
            self.window = (w, h);
            for (id, (point, format)) in self
                .buffers
                .into_iter()
                .zip([(COLOR, 0x8058), (DEPTH, 0x81a5)])
            {
                if self.sharp && point == COLOR {
                    if self.texture == 0 {
                        glGenTextures(1, &mut self.texture);
                    }
                    glActiveTexture(0x84c9);
                    glBindTexture(TEX, self.texture);
                    glTexParameteri(TEX, 0x2801, 0x2601);
                    glTexParameteri(TEX, 0x2800, 0x2601);
                    glTexImage2D(TEX, 0, 0x8058, w, h, 0, 0x1908, 0x1401, std::ptr::null());
                    glFramebufferTexture2D(FB, COLOR, TEX, self.texture, 0);
                    continue;
                }
                glBindRenderbuffer(RB, id);
                glRenderbufferStorage(RB, format, w * factor, h * factor);
                glFramebufferRenderbuffer(FB, point, RB, id);
            }
            self.ready = glCheckFramebufferStatus(FB) == 0x8cd5;
        }
        if factor == 2 && super::glGetError() != 0 {
            self.ready = false;
        }
        if !self.ready {
            glBindFramebuffer(FB, 0);
            return direct;
        }
        let scale = |n: i32| ((n * percent + 50) / 100).max(1);
        Frame {
            fb: self.fb,
            w: scale(w),
            h: scale(h),
            percent,
        }
    }
    pub unsafe fn free_targets(&mut self) {
        if self.fb != 0 {
            glDeleteFramebuffers(1, &self.fb);
            glDeleteRenderbuffers(2, self.buffers.as_ptr());
            glDeleteTextures(1, &self.texture);
            self.fb = 0;
            self.texture = 0;
            self.window = (0, 0);
        }
    }
    pub unsafe fn present(&self, frame: &Frame) -> i32 {
        if frame.fb != 0 {
            // Keep the scene bound for reading. Blit covers the complete window
            // independently of the viewport used for the low-resolution draw.
            discard_depth();
            if self.sharp {
                glBindFramebuffer(FB, 0);
                let (w, h) = self.window;
                let depth = glIsEnabled(0x0b71) != 0;
                glDisable(0x0b71);
                glViewport(0, 0, w, h);
                glUseProgram(self.filter);
                glActiveTexture(0x84c9);
                glBindTexture(TEX, self.texture);
                glUniform4f(
                    self.sizes,
                    frame.w as f32,
                    frame.h as f32,
                    w as f32,
                    h as f32,
                );
                glDrawArrays(4, 0, 3);
                glViewport(0, 0, frame.w, frame.h);
                if depth {
                    glEnable(0x0b71);
                }
                return frame.percent;
            }
            glBindFramebuffer(0x8ca9, 0); // GL_DRAW_FRAMEBUFFER
            glBlitFramebuffer(
                0,
                0,
                frame.w,
                frame.h,
                0,
                0,
                self.window.0,
                self.window.1,
                0x4000,
                0x2601,
            );
            glBindFramebuffer(FB, 0);
        }
        frame.percent
    }
}
