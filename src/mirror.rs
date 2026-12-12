// Small planar reflection target. Render only the terrain, with negative height.
// An alpha of zero leaves sky reflection to the water shader.
use super::*;
extern "C" {
    fn glGenFramebuffers(n: i32, ids: *mut u32);
    fn glBindFramebuffer(target: u32, id: u32);
    fn glGenRenderbuffers(n: i32, ids: *mut u32);
    fn glBindRenderbuffer(target: u32, id: u32);
    fn glRenderbufferStorage(target: u32, format: u32, width: i32, height: i32);
    fn glFramebufferTexture2D(target: u32, attachment: u32, kind: u32, texture: u32, level: i32);
    fn glFramebufferRenderbuffer(target: u32, attachment: u32, kind: u32, id: u32);
    fn glCheckFramebufferStatus(target: u32) -> u32;
    fn glClearColor(r: f32, g: f32, b: f32, a: f32);
}
const FB: u32 = 0x8d40;
const RB: u32 = 0x8d41;
const TEX: u32 = 0x0de1;
const W: i32 = 512;
const H: i32 = 288;
#[derive(Default)]
pub(super) struct Mirror {
    fb: u32,
    texture: u32,
    depth: u32,
}
impl Mirror {
    pub(super) unsafe fn init(&mut self) -> bool {
        glGenFramebuffers(1, &mut self.fb);
        glBindFramebuffer(FB, self.fb);
        glActiveTexture(0x84c6);
        glGenTextures(1, &mut self.texture);
        glBindTexture(TEX, self.texture);
        glTexImage2D(TEX, 0, 0x8058, W, H, 0, 0x1908, 0x1401, std::ptr::null());
        glTexParameteri(TEX, 0x2801, 0x2601);
        glTexParameteri(TEX, 0x2802, 0x812f);
        glTexParameteri(TEX, 0x2803, 0x812f);
        glFramebufferTexture2D(FB, 0x8ce0, TEX, self.texture, 0);
        glGenRenderbuffers(1, &mut self.depth);
        glBindRenderbuffer(RB, self.depth);
        glRenderbufferStorage(RB, 0x81a5, W, H);
        glFramebufferRenderbuffer(FB, 0x8d00, RB, self.depth);
        let ok = glCheckFramebufferStatus(FB) == 0x8cd5;
        glBindFramebuffer(FB, 0);
        ok
    }
    pub(super) unsafe fn begin(&self, divisor: i32) {
        glActiveTexture(0x84c6);
        glBindTexture(TEX, 0);
        glBindFramebuffer(FB, self.fb);
        glViewport(0, 0, W / divisor, H / divisor);
        glClearColor(0., 0., 0., 0.);
        glClear(0x4100);
    }
    pub(super) unsafe fn finish(&self, w: i32, h: i32, destination: u32) {
        glBindFramebuffer(FB, destination);
        glViewport(0, 0, w, h);
        glBindTexture(TEX, self.texture);
    }
}
