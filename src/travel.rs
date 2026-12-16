// Called only from the renderer thread. CPU generation cannot issue GL calls.
use super::*;
use planet::{Body, Planet};
use std::sync::{
    atomic::{AtomicU64, Ordering},
    mpsc, Arc,
};
const TEX: u32 = 0x0de1;
const UNITS: [u32; 7] = [0, 1, 2, 3, 4, 5, 8];
extern "C" {
    fn glTexStorage2D(target: u32, levels: i32, format: u32, w: i32, h: i32);
    fn glTexSubImage2D(
        target: u32,
        level: i32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        format: u32,
        kind: u32,
        data: *const u8,
    );
    fn glDeleteTextures(n: i32, textures: *const u32);
}
#[derive(Default)]
struct Textures([u32; 7]);
impl Textures {
    unsafe fn bind(&self) {
        for (id, unit) in self.0.iter().zip(UNITS) {
            glActiveTexture(0x84c0 + unit);
            glBindTexture(TEX, *id);
        }
    }
    unsafe fn delete(&mut self) {
        glDeleteTextures(7, self.0.as_ptr());
        self.0 = [0; 7];
    }
}
struct Upload {
    planet: Arc<Planet>,
    textures: Textures,
    layer: usize,
    row: usize,
}
impl Upload {
    fn new(planet: Arc<Planet>) -> Self {
        Self {
            planet,
            textures: Textures::default(),
            layer: 0,
            row: 0,
        }
    }
    // At most 256 KiB of source texels and one mip chain per tick.
    unsafe fn step(&mut self) -> bool {
        let i = self.layer;
        let (data, w, h) = self.planet.layers()[i];
        let bpp = data.len() / (w * h);
        let river = i == 6;
        glActiveTexture(0x84c0 + UNITS[i]);
        let id = &mut self.textures.0[i];
        if self.row == 0 {
            glGenTextures(1, id);
            glBindTexture(TEX, *id);
            glTexParameteri(TEX, 0x2801, if river { 0x2600 } else { 0x2703 });
            if river {
                glTexParameteri(TEX, 0x2800, 0x2600);
            }
            if i != 2 && i != 4 {
                glTexParameteri(TEX, 0x2803, 0x812f);
            }
            let levels = if river {
                1
            } else {
                w.max(h).ilog2() as i32 + 1
            };
            glTexStorage2D(
                TEX,
                levels,
                if river {
                    0x8814
                } else if bpp == 2 {
                    0x822b
                } else {
                    0x8058
                },
                w as i32,
                h as i32,
            );
        } else {
            glBindTexture(TEX, *id);
        }
        let n = (262144 / (w * bpp)).min(h - self.row);
        glTexSubImage2D(
            TEX,
            0,
            0,
            self.row as i32,
            w as i32,
            n as i32,
            if bpp == 2 { 0x8227 } else { 0x1908 },
            if river { 0x1406 } else { 0x1401 },
            data[self.row * w * bpp..].as_ptr(),
        );
        self.row += n;
        if self.row == h {
            if !river {
                glGenerateMipmap(TEX);
            }
            self.row = 0;
            self.layer += 1;
        }
        self.layer == 7
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
struct Request {
    body: Body,
    version: i32,
    serial: u64,
}
struct Work {
    send: mpsc::Sender<Request>,
    recv: mpsc::Receiver<(Request, Arc<Planet>)>,
}
impl Work {
    fn start(ticket: Arc<AtomicU64>) -> Option<Self> {
        let (send, jobs) = mpsc::channel::<Request>();
        let (out, recv) = mpsc::sync_channel(1);
        std::thread::Builder::new()
            .name("aster-world".into())
            .spawn(move || {
                while let Ok(req) = jobs.recv() {
                    let cancel = || ticket.load(Ordering::Acquire) != req.serial;
                    if cancel() {
                        continue;
                    }
                    if let Some(p) = Planet::generate(req.body, req.version, cancel) {
                        if !cancel() && out.send((req, Arc::new(p))).is_err() {
                            break;
                        }
                    }
                }
            })
            .ok()?;
        Some(Self { send, recv })
    }
}
#[derive(Default)]
pub(super) struct Travel {
    active: Textures,
    upload: Option<Upload>,
    worker: Option<Work>,
    ticket: Arc<AtomicU64>,
    pending: Option<Request>,
}
impl Travel {
    pub(super) unsafe fn init(&mut self, program: u32) -> bool {
        // A new EGL context has its own namespace. Never delete old names here.
        if let Some(u) = self.upload.take() {
            self.upload = Some(Upload::new(u.planet));
        }
        for (unit, name) in [
            c"globe",
            c"terrain",
            c"ridges",
            c"climateMap",
            c"cloudsTex",
            c"isles",
            c"riverMap",
        ]
        .iter()
        .enumerate()
        {
            glUniform1i(
                glGetUniformLocation(program, name.as_ptr().cast()),
                UNITS[unit] as i32,
            );
        }
        let mut upload = Upload::new(planet::snapshot());
        while !upload.step() {}
        self.active = upload.textures;
        glGetError() == 0
    }
    unsafe fn request(&mut self, body: Body, version: i32) -> i32 {
        if !body.valid() || !planet::supported(version) || (body == planet::HOME && version != 1) {
            return -1;
        }
        let serial = self.ticket.fetch_add(1, Ordering::AcqRel) + 1;
        if let Some(mut old) = self.upload.take() {
            old.textures.delete();
        }
        self.pending = None;
        if planet::read(|p| p.body == body && p.version == version) {
            return 0;
        }
        if self.worker.is_none() {
            self.worker = Work::start(self.ticket.clone());
        }
        let req = Request {
            serial,
            body,
            version,
        };
        if self
            .worker
            .as_ref()
            .is_some_and(|w| w.send.send(req).is_ok())
        {
            self.pending = Some(req);
            1
        } else {
            -1
        }
    }
    unsafe fn advance(&mut self) -> i32 {
        let Some(req) = self.pending else { return 0 };
        if self.upload.is_none() {
            match self.worker.as_ref().unwrap().recv.try_recv() {
                Ok((tag, p)) if tag == req => self.upload = Some(Upload::new(p)),
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.pending = None;
                    self.worker = None;
                    return -1;
                }
                _ => return 1,
            }
        }
        let u = self.upload.as_mut().unwrap();
        let done = u.step();
        if glGetError() != 0 {
            u.textures.delete();
            self.active.bind();
            self.pending = None;
            self.upload = None;
            return -1;
        }
        if !done {
            self.active.bind();
            return 10 + (u.layer * 12) as i32;
        }
        let u = self.upload.take().unwrap();
        self.active.delete();
        self.active = u.textures;
        self.active.bind();
        planet::bind(u.planet);
        self.pending = None;
        100
    }
}
#[no_mangle]
unsafe extern "system" fn Java_space_aster_Main_travel(
    _: Ptr,
    _: Ptr,
    x: i32,
    y: i32,
    slot: i32,
    version: i32,
) -> i32 {
    STATE.with_borrow_mut(|e| e.travel.request(Body { x, y, slot }, version))
}
#[no_mangle]
unsafe extern "system" fn Java_space_aster_Main_advance(_: Ptr, _: Ptr) -> i32 {
    STATE.with_borrow_mut(|e| {
        let status = e.travel.advance();
        if status == 100 {
            foundations::reset();
            e.surface.clear_world();
            e.rig.clear();
            e.cam = Camera {
                zoom: 512.,
                ..Camera::default()
            };
            e.walk = Default::default();
            e.time = 0.;
            e.dive = 0.;
            e.solar = Solar::default();
            e.weather.seconds = 0.;
            e.weather.thunder = false;
        }
        status
    })
}
#[no_mangle]
extern "system" fn Java_space_aster_Main_seed(
    _: Ptr,
    _: Ptr,
    x: i32,
    y: i32,
    slot: i32,
    version: i32,
    stream: i32,
) -> i32 {
    Body { x, y, slot }.seed(version, stream as u32) as i32
}
// Four RGB565 pixels per call for the Android atlas. No driver readback.
#[no_mangle]
extern "system" fn Java_space_aster_Main_chart(_: Ptr, _: Ptr, i: i32) -> i64 {
    if !(0..24576).contains(&i) {
        return 0;
    }
    // Chart 2 is an on-demand inset around the founder at six metres per
    // texel. The UI renders the large landing chart underneath when panning.
    let (origin, step) = if i >= 16384 {
        STATE.with_borrow(|e| ([e.cam.yaw * 1e5, e.cam.pitch * 1e5], 6.))
    } else {
        ([0., 0.], 96.)
    };
    planet::read(|p| {
        let k = (i as usize % 8192) * 4;
        let scale = p.width / 256;
        let mut bits = 0u64;
        for j in 0..4 {
            let x = (k % 256 + j) * scale + scale / 2;
            let y = (127 - k / 256) * scale + scale / 2;
            let a = if i < 8192 {
                let start = 4 * (y * p.width + x);
                [p.map[start], p.map[start + 1], p.map[start + 2]]
            } else {
                // Both landing charts run north up.
                let east = origin[0] + ((k % 256 + j) as f32 - 127.5) * step;
                let north = origin[1] + (63.5 - (k / 256) as f32) * step;
                let h = surface::audio_height(east, north);
                let (delta, strength) = if i >= 16384 {
                    (12., 0.027)
                } else {
                    (80., 0.004)
                };
                let shade = (0.91
                    + (h - surface::audio_height(east - delta, north + delta)) * strength)
                    .clamp(0.5, 1.25);
                let terrain = if river::bank(east, north) < 44. {
                    [77., 230., 221.]
                } else if h < -30. {
                    [16., 63., 91.]
                } else if h < 0. {
                    [23., 132., 156.]
                } else if h < 12. {
                    [241., 200., 136.]
                } else if p.version >= 2
                    && h < 550.
                    && crate::world::woodland(east, north, p.plants) > 0.42
                {
                    [26., 99., 83.]
                } else if h < 120. {
                    [88., 166., 114.]
                } else if h < 300. {
                    [58., 124., 94.]
                } else if h < 550. {
                    [125., 142., 148.]
                } else {
                    [222., 238., 241.]
                };
                terrain.map(|v| (v * shade) as u8)
            };
            let rgb = ((a[0] as u64 >> 3) << 11) | ((a[1] as u64 >> 2) << 5) | (a[2] as u64 >> 3);
            bits |= rgb << (16 * j);
        }
        bits as i64
    })
}

#[no_mangle]
extern "system" fn Java_space_aster_Main_currentBody(_: Ptr, _: Ptr) -> i64 {
    planet::read(|p| p.body.id() as i64)
}
