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
    sample: Option<Sample>,
    cell: DryCell,
}
impl Mirror {
    pub(super) unsafe fn init(&mut self) -> bool {
        self.reset();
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
        // Discard only the transient depth attachment on tile GPUs.
        super::super::display::discard_depth();
        glBindFramebuffer(FB, destination);
        glViewport(0, 0, w, h);
        glBindTexture(TEX, self.texture);
    }
}

// The reflection contains terrain and (on High) islands. Water ripples,
// highlights, foam and sky reflections are evaluated in the main pass.
#[derive(Clone, Copy)]
pub(super) struct Sample {
    pub camera: Camera,
    pub framing: [f32; 3],
    pub size: [i32; 2],
    pub shadows: i32,
    pub divisor: i32,
    pub sun: [f32; 3],
    pub air: Air,
    pub time: f32,
}
impl Sample {
    fn reusable(self, next: Self) -> bool {
        let age = (next.time - self.time) * 500.;
        let weather_age = next.air.field[2] - self.air.field[2];
        let limit = if self.divisor == 1 { 0.066 } else { 0.125 };
        self.camera == next.camera
            && self.framing == next.framing
            && self.air.event[0] == next.air.event[0]
            && self.air.world == next.air.world
            && self.size == next.size
            && self.shadows == next.shadows
            && self.divisor == next.divisor
            && self.air.field[3] == next.air.field[3]
            && (0.0..limit).contains(&age)
            && (weather_age - age).abs() < 0.001
            && self.air.values[3] == 0.
            && next.air.values[3] == 0.
            && self
                .air
                .values
                .iter()
                .zip(next.air.values)
                .all(|(a, b)| (a - b).abs() < 0.012)
            && self
                .sun
                .iter()
                .zip(next.sun)
                .all(|(a, b)| (a - b).abs() < 0.003)
    }
}

// A low camera cannot see the sea beyond the geometric horizon. Scan the
// local height atlas once per 128 m cell, including an extra border for
// bilinear filtering, the terrain grid and the camera's motion in the cell.
// Outside the unmixed atlas, near the river or at altitude, always draw.
#[derive(Default)]
struct DryCell(Option<([i32; 2], bool)>);
impl DryCell {
    fn dry(&mut self, cam: &Camera, eye: f32) -> bool {
        let x = cam.yaw * 100000.;
        let z = cam.pitch * 100000.;
        if eye > 16. || x * x + z * z > 4000. * 4000. || audio_height(x, z).max(0.) + eye > 16. {
            return false;
        }
        let key = [x, z].map(|v| (v / 128.).round() as i32);
        if let Some((old, dry)) = self.0 {
            if old == key {
                return dry;
            }
        }
        // sqrt(2 * 100000 * 16) < 1790 m.
        let [a, b] = key.map(|v| v as f32 * 128.);
        let dry = planet::read(|p| {
            if p.body == planet::HOME && a >= -2300. && a <= 4060. && b >= -1020. {
                return false;
            }
            let pixel = |v: f32| ((v / 20000. + 0.5) * p.size as f32) as usize;
            let left = pixel(a - 2300.);
            let right = pixel(a + 2300.);
            (pixel(b - 2300.)..=pixel(b + 2300.)).all(|row| {
                p.isles[(row * p.size + left) * 4..(row * p.size + right + 1) * 4]
                    .chunks_exact(4)
                    .all(|t| u16::from_be_bytes([t[0], t[1]]) > 6144)
            })
        });
        self.0 = Some((key, dry));
        dry
    }
}
impl Mirror {
    pub(super) fn reset(&mut self) {
        self.sample = None;
        self.cell = DryCell::default();
    }
    pub(super) fn visible(&mut self, cam: &Camera, eye: f32) -> bool {
        !self.cell.dry(cam, eye)
    }
    pub(super) fn refresh(&mut self, next: Sample) -> bool {
        if self.sample.is_some_and(|s| s.reusable(next)) {
            return false;
        }
        self.sample = Some(next);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cache_expires_and_invalidates() {
        let mut mirror = Mirror::default();
        let cam = Camera::default();
        let mut sample = Sample {
            camera: cam,
            framing: [0.; 3],
            size: [1088, 500],
            shadows: 2,
            divisor: 1,
            sun: [0., 1., 0.],
            air: weather::Weather::default().tick(&cam, 0., 21, 100),
            time: 0.,
        };
        assert!(mirror.refresh(sample));
        sample.time = 0.02 / 500.;
        sample.air.field[2] = 0.02;
        assert!(!mirror.refresh(sample));
        sample.time = 0.07 / 500.;
        sample.air.field[2] = 0.07;
        assert!(mirror.refresh(sample));
        sample.camera.heading += 0.001;
        assert!(mirror.refresh(sample));
        sample.air.values[3] = 1.;
        assert!(mirror.refresh(sample));
        sample.air.values[3] = 0.;
        assert!(mirror.refresh(sample));
        mirror.reset();
        assert!(mirror.refresh(sample));
    }
}
