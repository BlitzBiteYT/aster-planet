#[path = "foundations.rs"]
pub(crate) mod foundations;
#[path = "sound.rs"]
mod sound;
#[path = "travel.rs"]
mod travel;
use super::*;
// Every model that follows the ground must share its river and height decoder.
macro_rules! grounded {
    ($($source:literal),+) => {
        concat!("#version 300 es\nprecision highp float;\n",
                include_str!("waterways.glsl"), include_str!("heights.glsl"),
                $(include_str!($source)),+)
    };
}
#[path = "cinema.rs"]
mod cinema;
#[path = "display.rs"]
mod display;
#[path = "surface.rs"]
mod surface;
#[path = "tablet.rs"]
mod tablet;
#[path = "weather.rs"]
mod weather;
use std::{cell::RefCell, ffi::c_void};
use weather::Air;
#[link(name = "GLESv2")]
extern "C" {
    fn glCreateShader(kind: u32) -> u32;
    fn glShaderSource(s: u32, n: i32, src: *const *const u8, len: *const i32);
    fn glCompileShader(s: u32);
    fn glAttachShader(p: u32, s: u32);
    fn glDeleteShader(s: u32);
    fn glCreateProgram() -> u32;
    fn glLinkProgram(p: u32);
    fn glGetProgramiv(p: u32, k: u32, v: *mut i32);
    fn glUseProgram(p: u32);
    fn glGetUniformLocation(p: u32, n: *const i8) -> i32;
    fn glUniform3f(u: i32, x: f32, y: f32, z: f32);
    fn glUniform4f(u: i32, x: f32, y: f32, z: f32, w: f32);
    fn glActiveTexture(unit: u32);
    fn glUniform1i(loc: i32, value: i32);
    fn glGenTextures(n: i32, t: *mut u32);
    fn glBindTexture(target: u32, t: u32);
    fn glTexParameteri(target: u32, key: u32, v: i32);
    fn glTexImage2D(
        target: u32,
        l: i32,
        f: i32,
        w: i32,
        h: i32,
        b: i32,
        fmt: u32,
        k: u32,
        data: *const u8,
    );
    fn glGenerateMipmap(target: u32);
    fn glViewport(x: i32, y: i32, w: i32, h: i32);
    fn glDrawArrays(mode: u32, first: i32, n: i32);
    fn glGetError() -> u32;
}
#[derive(Default)]
struct Engine {
    travel: travel::Travel,
    walk: surface::Walk,
    display: display::Display,
    rig: cinema::Rig,
    orbit: u32,
    solar: Solar,
    surface: surface::Surface,
    cam: Camera,
    budget: Budget,
    motion: quality::Motion,
    heat: i32,
    paced: bool,
    reading: bool,
    photo: i32,
    settings: quality::Settings,
    weather: weather::Weather,
    air: [i32; 5],
    time: f32,
    dive: f32,
    rain: f32,
    screen: i32,
    pose: i32,
    marker: i32,
    system: i32,
    light: i32,
}
thread_local! {static STATE:RefCell<Engine>=RefCell::default();}
type Ptr = *mut c_void;
fn system_sky() -> [f32; 3] {
    planet::read(|p| {
        if p.version == 1 {
            [-1., 0., 0.]
        } else {
            p.body.system()
        }
    })
}
const VERT: &str = "#version 300 es
void main(){
 vec2 p=vec2((gl_VertexID<<1)&2,gl_VertexID&2);
 gl_Position=vec4(p*2.-1.,1.,1.);
}";
unsafe fn program(vert: &str, frag: &str) -> u32 {
    let program = glCreateProgram();
    for (k, source) in [(0x8b31, vert), (0x8b30, frag)] {
        let s = glCreateShader(k);
        glShaderSource(s, 1, &source.as_ptr(), &(source.len() as i32));
        glCompileShader(s);
        glAttachShader(program, s);
        glDeleteShader(s);
    }
    glLinkProgram(program);
    let mut ok = 0;
    glGetProgramiv(program, 0x8b82, &mut ok);
    if ok == 0 {
        #[cfg(not(target_os = "android"))]
        {
            extern "C" {
                fn glGetProgramInfoLog(p: u32, size: i32, n: *mut i32, out: *mut u8);
            }
            let mut msg = [0; 4096];
            let mut len = 0;
            glGetProgramInfoLog(program, 4096, &mut len, msg.as_mut_ptr());
            eprintln!("{}", String::from_utf8_lossy(&msg[..len as usize]));
        }
        return 0;
    }
    program
}
// The GLSurfaceView thread owns a fresh ES3 context on each creation.
#[no_mangle]
unsafe extern "system" fn Java_space_aster_Main_init(_: Ptr, _: Ptr) -> i32 {
    if !STATE.with_borrow_mut(|e| e.surface.init()) {
        return 0;
    }
    let program = program(
        VERT,
        concat!(
            "#version 300 es\nprecision highp float;\n",
            include_str!("waterways.glsl"),
            include_str!("climate.glsl"),
            include_str!("palette.glsl"),
            include_str!("planet.frag")
        ),
    );
    if program == 0 {
        return 0;
    }
    glUseProgram(program);
    STATE.with_borrow_mut(|e| {
        e.display = display::Display::default();
        e.orbit = program;
        e.air = Air::slots(program);
        e.screen = glGetUniformLocation(program, c"screen".as_ptr().cast());
        e.light = glGetUniformLocation(program, c"sun".as_ptr().cast());
        e.system = glGetUniformLocation(program, c"systemSky".as_ptr().cast());
        e.marker = glGetUniformLocation(program, c"settlement".as_ptr().cast());
        e.pose = glGetUniformLocation(program, c"pose".as_ptr().cast());
    });
    STATE.with_borrow_mut(|e| e.travel.init(program) as i32)
}
#[no_mangle]
unsafe extern "system" fn Java_space_aster_Main_frame(
    _: Ptr,
    _: Ptr,
    w: i32,
    h: i32,
    x: f32,
    y: f32,
    zoom: f32,
    ms: f32,
    reset: i32,
) -> i32 {
    STATE.with_borrow_mut(|e| {
        let reset = if !planet::home() && (7..=15).contains(&reset) {
            6
        } else {
            reset
        };
        let slow = e.settings.slow || e.paced;
        let capture = e.photo & 28 != 0;
        if e.photo == 0 && !e.reading {
            e.budget.tick_target(ms, slow);
            e.motion.tick(ms, [x, y, zoom], slow, e.budget.percent);
        }
        let ms = if e.photo & 2 != 0 || capture { 0. } else { ms };
        if matches!(reset, 1 | 6..=15) {
            e.walk.active = false;
            e.dive = 0.;
            e.cam = Camera::default();
            e.rig.clear();
            e.solar = Solar::default();
            if reset == 6 {
                e.cam.zoom = 512.;
            } else if reset == 7 {
                e.cam = Camera {
                    zoom: 112.,
                    yaw: -3930. / 100000.,
                    pitch: -3810. / 100000.,
                    heading: 0.44,
                };
                e.solar.select(1);
            } else if (13..=15).contains(&reset) {
                // Three extra waypoints on one continuous course. No separate level.
                let (z, heading, zoom) =
                    [(1490., 0.29, 512.), (1935., 0.48, 512.), (1630., 0., 59.)]
                        [(reset - 13) as usize];
                let [x, _, width, _] = river::section(z);
                e.cam = Camera {
                    yaw: (x + if reset == 15 { 0. } else { -width - 1.7 }) / 100000.,
                    pitch: z / 100000.,
                    heading,
                    zoom,
                };
            } else if reset >= 8 {
                // Metres east/north, heading in radians. All tour stops are
                // real locations on the same navigable planet.
                let (east, north, heading) = [
                    (-5400., 2880., 2.86),
                    (3400., -4960., 2.15),
                    (750., -4510., -0.12),
                    (5660., 3130., -0.05),
                    (4850., -1330., 0.42),
                ][(reset - 8) as usize];
                e.cam = Camera {
                    yaw: east / 100000.,
                    pitch: north / 100000.,
                    heading,
                    zoom: 512.,
                };
                if reset == 12 {
                    e.solar.select(1);
                }
            }
            e.time = 0.;
        } else {
            if !foundations::building() {
                let (x, y) = if e.walk.active && foundations::enabled() {
                    (foundations::look(x, y), 0.)
                } else {
                    (x, y)
                };
                e.rig.input(&mut e.cam, &mut e.walk, x, y, zoom, ms, e.time);
            }
            if (2..=5).contains(&reset) {
                e.solar.select((reset - 2) as usize);
            } else if reset == 16 {
                e.solar.select(4); // Sunrise. Keep actions 6–15 for tour stops.
            } else if e.cam.zoom > 12. {
                let speed = planet::read(|p| [1., 0.4, 0.2, 0.1][planet::option(p.version, 11)]);
                e.solar.advance(ms.min(50.) * 0.001 * speed);
            }
            e.time = (e.time + ms.min(50.) * 0.000002) % 1.;
        }
        let before = e.cam;
        let camera = foundations::step(e, ms);
        if e.walk.active && foundations::enabled() {
            e.rig.record(before, e.cam);
        }
        // A temporary quality snapshot leaves the gameplay preset and
        // controller intact. Explicit switches still win in the preview.
        let mut quality = e.motion.quality(e.settings, e.budget.percent, w, h, e.heat);
        // While the tablet covers the view, use the low Auto budget without
        // feeding the intentionally slower refresh rate into the controller.
        if e.reading && e.photo == 0 && e.settings.preset == 0 {
            quality = e.settings.resolve(55, w, h);
        }
        if e.photo != 0 && (capture || e.heat == 0) {
            let mut settings = e.settings;
            settings.preset = 4;
            quality = settings.resolve(100, w, h);
            if capture {
                quality.resolution = if e.photo & 16 != 0 && e.heat == 0 {
                    300
                } else if e.photo & 8 != 0 && e.heat == 0 {
                    200
                } else {
                    100
                };
            }
        }
        let mut air = e
            .weather
            .tick(&camera, ms, reset, if quality.clouds { 100 } else { 55 });
        air.event[2] = e.solar.phase;
        air.world[3] = if e.photo != 0 && e.heat == 0 {
            4.
        } else if e.settings.preset != 0 {
            e.settings.preset as f32
        } else if !quality.clouds {
            1.
        } else if quality.reflections < 3 || quality.detail.foliage < 3 {
            2.
        } else {
            3.
        };
        if e.settings.no_flash {
            air.values[3] = 0.;
            e.weather.thunder = false;
        }
        if e.heat > 0 && e.settings.preset == 0 {
            air.world[3] = air.world[3].min(if e.heat >= 25 { 1. } else { 2. });
        }
        e.rig.kind = air.event[0] as i32;
        e.rain = air.values[1];
        let post = (air.world[3] > 1. && e.cam.zoom > 6. && w.min(h) > 16) || e.photo != 0;
        let display = &mut e.display;
        let target = display.begin(w, h, quality.resolution, post);
        let (w, h) = (target.w, target.h);
        glViewport(0, 0, w, h);
        surface::background();
        let mut sun = e.solar.sun();
        let (s, c) = e.rig.lens.azimuth.sin_cos();
        (sun[0], sun[2]) = (sun[0] * c + sun[2] * s, sun[2] * c - sun[0] * s);
        let view = cinema::View::new(&camera, &e.rig, e.walk.active, w, h, sun);
        if e.cam.zoom < 8. {
            // Orbit draws no depth. A later Photo pass must see a clear sky.
            if post {
                surface::clear_depth();
            }
            glUseProgram(e.orbit);
            air.bind(e.air);
            glUniform3f(e.light, sun[0], sun[1], sun[2]);
            glUniform3f(e.screen, w as f32, h as f32, e.cam.zoom);
            let (s, c) = e.cam.pitch.sin_cos();
            let [a, b, camp] = foundations::marker();
            glUniform3f(e.marker, a, b, camp);
            let [hue, plane, slot] = system_sky();
            glUniform3f(e.system, hue, plane, slot);
            glUniform4f(e.pose, e.cam.yaw, e.time, c, s);
            glDrawArrays(4, 0, 3);
        }
        if e.cam.zoom > 6. {
            e.surface
                .draw(&camera, &target, quality, e.time, sun, air, e.dive, view);
        }
        let result = display.present(&target, view, air, e.rig.lens, sun[1], post);
        if capture && result > 100 {
            display.free_targets();
        }
        result
    })
}

#[no_mangle]
unsafe extern "system" fn Java_space_aster_Main_clearance(_: Ptr, _: Ptr) -> i32 {
    STATE.with_borrow(|e| {
        if e.cam.zoom <= 12. {
            0
        } else {
            e.cam.descent().0.round() as i32
        }
    })
}

// Host capture metadata. Read the live camera after replaying the Android
// entry points, so the test never needs a second copy of the tour poses.
#[cfg(not(target_os = "android"))]
#[no_mangle]
unsafe extern "C" fn aster_capture_state(out: *mut [f32; 8]) -> u32 {
    STATE.with_borrow(|e| {
        *out = [
            e.cam.yaw,
            e.cam.pitch,
            e.cam.heading,
            e.cam.zoom,
            e.solar.phase,
            e.time,
            e.weather.mode as f32,
            e.weather.seconds,
        ];
    });
    planet::read(|p| p.body.seed(p.version, 0))
}

// Free-camera probes are deliberately absent from the Android library.
// A positive depth immerses the probe below the sea-level surface.
#[cfg(not(target_os = "android"))]
#[no_mangle]
unsafe extern "C" fn aster_probe(
    x: f32,
    z: f32,
    heading: f32,
    zoom: f32,
    depth: f32,
    seconds: f32,
) {
    STATE.with_borrow_mut(|e| {
        e.cam = Camera {
            yaw: x / 100000.,
            pitch: z / 100000.,
            heading,
            zoom,
        };
        e.dive = depth.clamp(0., 100.);
        e.time = (seconds / 500.).rem_euclid(1.);
        e.weather.seconds = seconds.rem_euclid(360.);
    });
}

#[no_mangle]
unsafe extern "system" fn Java_space_aster_Main_upscale(_: Ptr, _: Ptr, enabled: i32) {
    STATE.with_borrow_mut(|e| e.display.filter(enabled != 0));
}

// Low bits select live or frozen preview. High bits request one native
// or supersampled exposure. Android supplies the state each draw.
#[no_mangle]
extern "system" fn Java_space_aster_Main_photoMode(_: Ptr, _: Ptr, flags: i32) {
    STATE.with_borrow_mut(|e| e.photo = flags & 31);
}

#[no_mangle]
extern "system" fn Java_space_aster_Main_pacing(_: Ptr, _: Ptr, heat: i32, slow: i32) {
    STATE.with_borrow_mut(|e| {
        if e.paced != (slow != 0) {
            e.paced = slow != 0;
            e.budget.count = 0;
            e.budget.total = 0.;
            e.motion = Default::default();
        }
        e.heat = heat.clamp(0, 25);
    });
}

#[no_mangle]
unsafe extern "system" fn Java_space_aster_Main_configure(
    _: Ptr,
    _: Ptr,
    preset: i32,
    distance: i32,
    resolution: i32,
    foliage: i32,
    reflections: i32,
    shadows: i32,
    clouds: i32,
    slow: i32,
    no_flash: i32,
    weather: i32,
) {
    STATE.with_borrow_mut(|e| {
        let next = quality::Settings {
            preset: preset.clamp(0, 4),
            distance: distance.clamp(0, 4),
            resolution: resolution.clamp(0, 4),
            foliage: foliage.clamp(0, 3),
            reflections: reflections.clamp(0, 3),
            shadows: shadows.clamp(0, 2),
            clouds: clouds.clamp(0, 2),
            slow: slow != 0,
            no_flash: no_flash != 0,
        };
        if next.slow != e.settings.slow || next.preset != e.settings.preset {
            e.budget = Budget::default();
            e.motion = Default::default();
        }
        e.settings = next;
        let mode = weather.clamp(0, 12);
        if e.weather.mode != mode {
            e.weather.mode = mode;
            e.weather.seconds = 0.;
            e.weather.thunder = false;
        }
    });
}

// GL-thread control bridge. Commands 0/1/2 select fly, land or return.
// A failed landing leaves the camera untouched.
#[no_mangle]
unsafe extern "system" fn Java_space_aster_Main_mode(_: Ptr, _: Ptr, cmd: i32) -> i32 {
    STATE.with_borrow_mut(|e| {
        match cmd {
            0 => e.walk.active = false,
            1 => {
                if !e.walk.land(&mut e.cam) {
                    return -1;
                }
            }
            2 => {
                if !e.walk.back(&mut e.cam) {
                    return -1;
                }
            }
            _ => (),
        }
        e.walk.active as i32
    })
}
#[no_mangle]
unsafe extern "system" fn Java_space_aster_Main_pose(_: Ptr, _: Ptr, index: i32) -> f32 {
    STATE.with_borrow(|e| {
        let safe = e.walk.safe.unwrap_or_default();
        [
            e.cam.yaw,
            e.cam.pitch,
            e.cam.heading,
            e.cam.zoom,
            e.solar.phase,
            e.walk.active as i32 as f32,
            safe.yaw,
            safe.pitch,
            safe.heading,
        ][index.clamp(0, 8) as usize]
    })
}
#[no_mangle]
unsafe extern "system" fn Java_space_aster_Main_restore(
    _: Ptr,
    _: Ptr,
    yaw: f32,
    pitch: f32,
    heading: f32,
    zoom: f32,
    phase: f32,
    walking: i32,
    sy: f32,
    sp: f32,
    sh: f32,
) -> i32 {
    use std::f32::consts::*;
    let valid = |y: f32, p: f32, h: f32| y.abs() <= PI && p.abs() <= FRAC_PI_2 && h.abs() <= TAU;
    if !valid(yaw, pitch, heading)
        || !valid(sy, sp, sh)
        || !(1. ..=512.).contains(&zoom)
        || !(0. ..=1.).contains(&phase)
    {
        return -1;
    }
    STATE.with_borrow_mut(|e| {
        e.cam = Camera {
            yaw,
            pitch,
            heading,
            zoom,
        };
        e.solar.phase = phase;
        e.walk.active = false;
        e.walk.safe = Some(Camera {
            yaw: sy,
            pitch: sp,
            heading: sh,
            zoom: 512.,
        });
        if walking != 0 && !e.walk.land(&mut e.cam) {
            e.walk.back(&mut e.cam);
        }
        e.walk.active as i32
    })
}
