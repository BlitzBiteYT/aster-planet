// The GL thread owns one active expedition. Generated maps stay immutable.
// Numeric commands and queries are mirrored in android/Expedition.java.
use super::*;
use crate::{planet, river};
use std::collections::HashSet;
use surface::audio_height as height;

#[path = "plots.rs"]
mod plots;
pub use plots::*;
#[path = "gait.rs"]
mod gait;
pub use gait::{delta, Gait};
#[path = "worksites.rs"]
mod worksites;
pub use worksites::*;
#[path = "expedition_save.rs"]
mod expedition_save;
type Pos = [f32; 2];
pub const WOOD: usize = 0;
pub const STONE: usize = 1;
pub const FOOD: usize = 2;
pub const IRON: usize = 3;
pub const CRYSTAL: usize = 4;
pub const HERB: usize = 5;
pub const ORE: usize = 6;
pub const CAVE: usize = 7;
pub const RUIN: usize = 8;
pub const EMPTY: usize = 9;
pub const HERD: usize = 10;
pub const LAND: usize = 11;
pub const CACHE: usize = 12;
pub type Stock = [i32; 7];
fn pos(c: Camera) -> Pos {
    [c.yaw * 1e5, c.pitch * 1e5]
}
pub fn dist(a: Pos, b: Pos) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}
pub fn shifted([x, z]: Pos, angle: f32, right: f32, forward: f32) -> Pos {
    let (s, c) = angle.sin_cos();
    [x + c * right + s * forward, z - s * right + c * forward]
}
#[derive(Clone, Copy, Default, Debug)]
pub struct Target {
    pub at: Pos,
    pub kind: usize,
}
#[derive(Default)]
pub struct Game {
    pub active: bool,
    pub crest: usize,
    pub third: bool,
    pub look: f32,
    pub chase: f32,
    pub survival: bool,
    pub stock: Stock,
    pub kit: i32,
    pub people: i32,
    pub lots: Vec<Lot>,
    pub sites: Vec<Target>,
    pub scan: Option<Target>,
    harvested: Vec<(Target, f32)>,
    pub known: i32,
    pub preview: Option<Lot>,
    pub snap: bool,
    pub reason: i32,
    pub cursor: Pos,
    pub turn: f32,
    pub tick: f32,
    pub feet: Pos,
    pub heading: f32,
    pub walking: bool,
    pub wet: bool,
    pub stick: Pos,
    pub sprint: bool,
    pub gait: Gait,
    watching: Option<usize>,
    focus: Pos,
    sight: f32,
    pub jump: f32,
    pub speed: f32,
    stamina: f32,
    hunger: f32,
    temp: i32,
    production: f32,
    pub burst: Target,
    pub flash: f32,
    view: Option<(f32, f32)>,
    // Index occupied metres once on edit, including vegetation margins.
    cleared: HashSet<(i32, i32)>,
    cut: HashSet<(u32, u32)>,
    revision: u32,
    words: Vec<i32>,
}
thread_local! {static GAME:RefCell<Game>=RefCell::default();}
pub fn read<T>(f: impl FnOnce(&Game) -> T) -> T {
    GAME.with_borrow(f)
}
pub fn reset() {
    GAME.with_borrow_mut(|g| *g = Game::default())
}
pub fn enabled() -> bool {
    read(|g| g.active)
}
pub fn revision() -> u32 {
    read(|g| g.revision)
}
pub fn view(default: (f32, f32)) -> (f32, f32) {
    read(|g| g.view.unwrap_or(default))
}
pub fn removed(x: f32, z: f32) -> bool {
    read(|g| g.active && g.hidden([x, z]))
}
// A camera may peer through a canopy. Hide only the obstructing instances
// in this view, keeping resources and player collision unchanged.
pub fn obscures(x: f32, z: f32, layer: usize) -> bool {
    read(|g| {
        if !g.active {
            return false;
        }
        if g.hidden([x, z]) {
            return true;
        }
        if g.walking
            && layer > 1
            && g.gait.orbit.is_some()
            && (x - g.focus[0]).hypot(z - g.focus[1]) < 1.24
        {
            return true;
        }
        if !g.walking || layer > 1 {
            return false;
        }
        if let Some(l) = g.preview {
            let [w, d] = l.extent();
            return (x - l.at[0]).abs() < w + 1. && (z - l.at[1]).abs() < d + 1.;
        }
        if g.chase > 0. {
            let (s, c) = g.sight.sin_cos();
            let (dx, dz) = (x - g.focus[0], z - g.focus[1]);
            let back = -dx * s - dz * c;
            return back > 0.
                && back < g.chase + 1.2
                && (dx * c - dz * s).abs() < if layer == 0 { 2.1 } else { 1. };
        }
        (x - g.feet[0]).abs() < 0.74 && (z - g.feet[1]).abs() < 0.74
    })
}
pub fn water([x, z]: Pos) -> bool {
    height(x, z) < 0.12 || river::bank(x, z) < 0.45
}
pub fn floor([x, z]: Pos) -> f32 {
    let h = height(x, z).max(0.);
    if river::bank(x, z) < 0.45 {
        h.max(river::section(z)[1])
    } else {
        h
    }
}
impl Game {
    fn hidden(&self, [x, z]: Pos) -> bool {
        self.cleared.contains(&(x.floor() as i32, z.floor() as i32))
            || self.cut.contains(&(x.to_bits(), z.to_bits()))
    }
    fn rebuild(&mut self) {
        self.revision = self.revision.wrapping_add(1);
        self.cut = self
            .harvested
            .iter()
            .map(|(t, _)| (t.at[0].to_bits(), t.at[1].to_bits()))
            .collect();
        self.cleared.clear();
        let mut clear = |[x, z]: Pos, [w, d]: Pos| {
            for a in (x - w - 0.55).floor() as i32..=(x + w + 0.55).floor() as i32 {
                for b in (z - d - 0.55).floor() as i32..=(z + d + 0.55).floor() as i32 {
                    self.cleared.insert((a, b));
                }
            }
        };
        for l in &self.lots {
            clear(l.at, l.extent());
        }
        for t in &self.sites {
            clear(t.at, [site_radius(t.kind); 2]);
        }
    }
    fn new(crest: usize) -> Self {
        let mut g = Self {
            active: true,
            third: true,
            crest,
            stock: [35, 25, 10, 4, 1, 0, 0],
            stamina: 100.,
            hunger: 100.,
            snap: true,
            ..Default::default()
        };
        let seed = planet::read(|p| p.body.seed(p.version, 3));
        // One deterministic cluster around the coast. Reject flooded sites and
        // keep the launch clearing even on a narrow island.
        for (i, kind) in [CACHE, HERD, RUIN, CAVE, EMPTY].into_iter().enumerate() {
            let base = [16., 36., 60., 85., 122.][i];
            for j in 0..96 {
                let a = (seed % 6283) as f32 * 0.001 + j as f32 * 2.39996 + i as f32;
                let p = shifted(
                    [0., 0.],
                    a,
                    0.,
                    base + ((seed >> i) % 9) as f32 + (j / 8) as f32 * 2.,
                );
                let r = site_radius(kind);
                if g.sites
                    .iter()
                    .any(|t| dist(t.at, p) < r + site_radius(t.kind) + 4.)
                {
                    continue;
                }
                let h = floor(p);
                if h > 0.65
                    && [[r, 0.], [-r, 0.], [0., r], [0., -r]]
                        .iter()
                        .all(|[dx, dz]| {
                            let y = height(p[0] + dx, p[1] + dz);
                            y > 0.1 && (y - h).abs() < 1.8
                        })
                {
                    g.sites.push(Target { at: p, kind });
                    break;
                }
            }
        }
        g.rebuild();
        g
    }
    pub(super) fn locate(&self, filter: i32, here: Pos) -> Option<Target> {
        let mut best = None;
        let mut reach = if self.kit & 2 != 0 { 170. } else { 90. };
        if filter == 4 {
            reach = 400.
        }
        let mut offer = |t: Target| {
            let d = dist(t.at, here);
            if d < reach {
                reach = d;
                best = Some(t);
            }
        };
        if matches!(filter, 0 | 4 | 5 | 7) {
            for &t in &self.sites {
                if (filter == 4 && t.kind == HERD)
                    || (filter == 5 && t.kind != HERD)
                    || (filter == 7 && t.kind != CACHE)
                {
                    continue;
                }
                if self.known & (1 << t.kind) == 0 || (t.kind == HERD && filter == 5) {
                    offer(t)
                }
            }
        }
        if matches!(filter, 0..=3) {
            let radius = if filter == 0 {
                5.
            } else if self.kit & 2 != 0 {
                150.
            } else {
                80.
            };
            surface::resources(here, radius, |p, k| {
                if (filter == 0 || filter == k + 1) && !self.hidden(p) {
                    offer(Target {
                        at: p,
                        kind: k as usize,
                    });
                }
            });
        }
        if filter == 6 {
            let l = Lot::blueprint(if self.lots.is_empty() { HALL } else { HOUSE });
            for ring in 0..15 {
                for n in 0..16 {
                    let at = shifted(
                        here,
                        n as f32 * std::f32::consts::FRAC_PI_8,
                        0.,
                        8. + ring as f32 * 2.,
                    );
                    let mut trial = Lot { at, ..l };
                    if self.validate(&mut trial, here, false) == 0 {
                        return Some(Target { at, kind: LAND });
                    }
                }
            }
        }
        best
    }
    fn collect(&mut self, p: Pos) -> i32 {
        let t = match self.scan {
            Some(t) if t.kind != LAND && dist(t.at, p) <= 5. => Some(t),
            _ => self.locate(0, p),
        };
        let Some(t) = t else { return 1 };
        if dist(t.at, p) > if self.kit & 1 != 0 { 5. } else { 4. } {
            return 1;
        }
        if t.kind == HERD && self.known & (1 << HERD) != 0 {
            return 30;
        }
        if t.kind < 7 {
            if self.harvested.len() >= 512 {
                return 18;
            }
            self.harvested.push((
                t,
                if t.kind == FOOD {
                    75.
                } else if t.kind == WOOD {
                    210.
                } else {
                    420.
                },
            ));
            self.rebuild();
        } else {
            self.known |= 1 << t.kind;
        }
        let mut loot = match t.kind {
            WOOD => [6, 0, 0, 0, 0, 0, 0],
            STONE => [0, 5, 0, 2, 0, 0, 0],
            FOOD => [0, 0, 4, 0, 0, 2, 0],
            CAVE => [0, 9, 0, 5, 5, 0, 3],
            RUIN => [4, 4, 0, 6, 2, 0, 2],
            EMPTY => [16, 8, 4, 3, 1, 1, 1],
            HERD => [0, 0, 2, 0, 1, 0, 0],
            _ => [12, 10, 6, 4, 2, 4, 1],
        };
        if self.kit & 1 != 0 && t.kind < 7 {
            for x in &mut loot {
                *x *= 2;
            }
        }
        self.add(loot);
        self.scan = None;
        self.burst = t;
        self.gait.reach = 1.;
        self.gait.scan = 0.;
        self.flash = 0.8;
        40 + t.kind as i32
    }
    fn add(&mut self, s: Stock) {
        for (a, b) in self.stock.iter_mut().zip(s) {
            *a = (*a + b).clamp(0, 99999);
        }
    }
    fn spend(&mut self, s: Stock) -> bool {
        if self.stock.iter().zip(s).any(|(a, b)| *a < b) {
            return false;
        }
        self.add(s.map(|n| -n));
        true
    }
    fn craft(&mut self, i: i32) -> i32 {
        let recipes = [
            [4, 3, 0, 0, 0, 0, 0],
            [0, 2, 0, 2, 1, 0, 0],
            [3, 0, 0, 0, 0, 2, 0],
            [0, 0, 0, 0, 0, 1, 0],
        ];
        if !(0..4).contains(&i) || self.kit & (1 << i) != 0 {
            return 2;
        }
        if !self.spend(recipes[i as usize]) {
            return 3;
        }
        if i == 3 {
            self.add([0, 0, 3, 0, 0, 0, 0]);
        } else {
            self.kit |= 1 << i;
        }
        0
    }
    fn advance(&mut self, dt: f32, e: &Engine) {
        self.tick = (self.tick + dt) % 3600.;
        self.flash = (self.flash - dt).max(0.);
        self.walking = e.walk.active;
        self.feet = pos(e.cam);
        self.heading = e.cam.heading;
        self.wet = self.walking && self.deck(self.feet).is_none() && water(self.feet);
        if !self.walking {
            self.preview = None;
            self.scan = None;
        }
        self.speed -= dt * 10.;
        self.jump = (self.jump + self.speed * dt).max(0.);
        if self.jump == 0. && self.speed <= 0. || self.wet || !self.walking {
            self.speed = 0.;
            self.jump = 0.;
        }
        let old = self.harvested.len();
        for (_, time) in &mut self.harvested {
            *time -= dt
        }
        self.harvested.retain(|(_, time)| *time > 0.);
        if old != self.harvested.len() {
            self.rebuild();
        }
        let moving =
            self.walking && self.preview.is_none() && self.stick[0].hypot(self.stick[1]) > 0.05;
        if self.walking {
            if moving || self.preview.is_some() {
                self.gait.orbit = None
            }
            self.gait
                .advance(dt, self.feet, self.heading, self.wet, self.jump);
        } else {
            self.gait = Gait::default();
        }
        if self.survival && self.walking {
            let warm = self.kit & 4 != 0
                || self
                    .lots
                    .iter()
                    .any(|l| l.kind == FIRE && dist(self.feet, l.at) < 7.);
            self.temp = if warm {
                20
            } else {
                planet::read(|p| [26, 11, 31, 38, -8, 42, 19, 21][p.biome() as usize])
                    - (e.rain * 7.) as i32
                    - if self.wet { 10 } else { 0 }
            };
            self.hunger = (self.hunger - dt * if moving { 0.28 } else { 0.11 }).max(0.);
            let factor = if !(3..=35).contains(&self.temp) || self.hunger < 20. {
                2.5
            } else {
                1.
            };
            self.stamina = (self.stamina
                + dt * if self.sprint && moving {
                    -10. * factor
                } else {
                    8. / factor
                })
            .clamp(0., 100.);
            if self.stamina == 0. {
                self.sprint = false;
            }
        } else {
            self.stamina = 100.;
        }
        self.work(dt);
        if self.reason == 3 && self.preview.is_some() && self.production < dt {
            self.aim(self.feet);
        }
    }
    fn camera(&mut self, e: &Engine) -> Camera {
        let mut c = e.cam;
        self.view = None;
        self.chase = 0.;
        if !self.walking {
            return c;
        }
        if self.gait.orbit.is_none() {
            self.watching = None;
        }
        let tracked = self.watching.and_then(|index| self.subject(index));
        if self.watching.is_some() && tracked.is_none() {
            self.watching = None;
            self.gait.orbit = None;
            self.look = 0.;
        }
        let p = tracked.map_or(pos(c), |s| s.0);
        self.focus = p;
        let base = self.deck(p).unwrap_or_else(|| floor(p));
        let (angle, back, up, tilt) = if self.preview.is_some() {
            (c.heading + self.turn, 8., 32., 1.06)
        } else if let Some(phi) = self.gait.orbit {
            self.chase = if tracked.is_some() { 2.42 } else { 2.65 };
            let (yaw, center) = tracked.map_or(
                (c.heading, 0.97 + self.jump - 0.7 * self.gait.swimming),
                |s| (s.1, s.2),
            );
            let a = yaw + phi;
            let up = (center + 0.22 + 1.95 * self.look.clamp(-0.21, 0.85)).max(0.64);
            (a, self.chase, up, ((up - center) / self.chase).atan())
        } else if self.third {
            let mut distance: f32 = 5.85;
            for n in 1..=12 {
                let q = shifted(p, c.heading, 0., -0.5 * n as f32);
                if self.lots.iter().any(|l| {
                    let [w, d] = l.extent();
                    !l.route()
                        && l.kind != FARM
                        && (q[0] - l.at[0]).abs() < w + 0.6
                        && (q[1] - l.at[1]).abs() < d + 0.6
                }) {
                    distance = (0.5 * n as f32 - 0.65).max(0.);
                    break;
                }
            }
            self.chase = distance;
            (
                c.heading,
                distance,
                1.66 + distance * 0.197 + self.jump - 0.51 * self.gait.swimming,
                0.161 + self.look.clamp(-0.19, 0.58),
            )
        } else {
            (
                c.heading,
                0.,
                if self.wet { 0.68 } else { 1.79 + self.jump },
                0.055 + self.look,
            )
        };
        self.sight = angle;
        c.heading = angle;
        let q = shifted(p, angle, 0., -back);
        c.yaw = q[0] / 1e5;
        c.pitch = q[1] / 1e5;
        let eye = (base + up - height(q[0], q[1]).max(0.)).max(0.55);
        self.view = Some((eye, tilt));
        c
    }
}
pub(super) fn step(e: &mut Engine, ms: f32) -> Camera {
    if !enabled() {
        return e.cam;
    }
    let dt = ms.clamp(0., 100.) * 0.001;
    let (stick, speed) = read(|g| {
        (
            g.stick,
            if g.preview.is_some() {
                0.
            } else if g.wet {
                2.3
            } else if g.sprint {
                7.
            } else {
                3.8
            },
        )
    });
    if e.walk.active && speed > 0. && dt > 0. && stick != [0., 0.] {
        let heading = e.cam.heading;
        e.cam.heading += stick[0].atan2(stick[1]);
        e.walk.input(
            &mut e.cam,
            0.,
            dt * speed * stick[0].hypot(stick[1]).min(1.) / 18.,
            1.,
        );
        e.cam.heading = heading;
        e.walk.safe = Some(e.cam);
    }
    GAME.with_borrow_mut(|g| {
        g.advance(dt, e);
        g.camera(e)
    })
}
pub fn look(x: f32, y: f32) -> f32 {
    if !x.is_finite() || !y.is_finite() {
        return 0.;
    }
    GAME.with_borrow_mut(|g| {
        g.look = (g.look - y * 1.32).clamp(-0.92, 1.03);
        if let Some(phi) = &mut g.gait.orbit {
            *phi = (*phi - x * 3.5).rem_euclid(std::f32::consts::TAU);
            0.
        } else {
            x
        }
    })
}
pub fn building() -> bool {
    read(|g| g.preview.is_some())
}
pub fn surface_at(p: Pos) -> Option<Result<f32, Pos>> {
    read(|g| {
        if !g.active {
            return None;
        }
        if let Some(deck) = g.deck(p) {
            return Some(Ok(deck));
        }
        for l in &g.lots {
            let [w, d] = l.extent();
            let delta = [p[0] - l.at[0], p[1] - l.at[1]];
            if delta[0].abs() < w && delta[1].abs() < d && !l.route() && l.kind != FARM {
                return Some(Err(if w - delta[0].abs() < d - delta[1].abs() {
                    [delta[0], 0.]
                } else {
                    [0., delta[1]]
                }));
            }
        }
        if water(p) {
            return Some(Ok(floor(p)));
        }
        None
    })
}
pub fn marker() -> [f32; 3] {
    read(|g| {
        g.lots
            .first()
            .map_or([0.; 3], |l| [l.at[0], l.at[1], (g.crest + 1) as f32])
    })
}

impl Game {
    fn query(&self, field: i32, i: i32, c: Camera) -> i32 {
        let p = pos(c);
        let target = self.scan.unwrap_or_default();
        let l = self.preview.unwrap_or_default();
        let job = self.lots.get(i as usize).copied().unwrap_or_default();
        match field {
            0 => self.active as i32,
            1 => self.crest as i32,
            2 => self.third as i32,
            3 => self.survival as i32,
            4 => self.stamina as i32,
            5 => self.hunger as i32,
            6 => self.temp,
            7 => self.kit,
            8 => self.people,
            9 => self.free(),
            10 => self.capacity(),
            11 => self.rank(),
            12 => self.lots.len() as i32,
            13 => self.preview.map_or(-1, |l| l.kind as i32),
            14 => self.reason,
            15 => self.snap as i32,
            16 => l.lift,
            17 => self.wet as i32,
            18 => self.sprint as i32,
            19 => self.scan.map_or(-1, |t| t.kind as i32),
            20 => dist(target.at, p).round() as i32,
            21 => (target.at[0] - p[0])
                .atan2(target.at[1] - p[1])
                .to_degrees()
                .round()
                .rem_euclid(360.) as i32,
            22 => self.stock.get(i as usize).copied().unwrap_or(0),
            23 => job.kind as i32,
            24 => job.level,
            25 => job.workers,
            26 => job.connected as i32,
            27 => (job.progress * 100.) as i32,
            28 => job.style as i32,
            29 => self.known,
            30..=36 => Lot::blueprint(i as usize).cost()[(field - 30) as usize],
            37 => self.unlock(Lot::blueprint(i as usize)),
            38 => self.sites.len() as i32,
            39 => (self.jump * 100.) as i32,
            40..=41 => (l.at[(field - 40) as usize] * 100.).round() as i32,
            42..=43 => (target.at[(field - 42) as usize] * 100.).round() as i32,
            44..=45 => (job.at[(field - 44) as usize] * 100.).round() as i32,
            46 => self.harvested.len() as i32,
            47 => l.rot,
            48 => self.tick as i32,
            50 => self.gait.orbit.is_some() as i32,
            51 => self.watching.map_or(-1, |i| i as i32),
            52 => self.output().get(i as usize).copied().unwrap_or(0),
            49 => self.sites.get(i as usize).map_or(-1, |t| t.kind as i32),
            _ => -1,
        }
    }
    fn command(&mut self, op: i32, a: i32, b: i32, c: Camera) -> i32 {
        let p = pos(c);
        let i = a as usize;
        match op {
            2 => {
                self.gait.orbit = None;
                self.third = !self.third;
                self.look = 0.;
            }
            3 => self.stick = [a, b].map(|n| n.clamp(-1000, 1000) as f32 / 1000.),
            4 => {
                if self.wet || self.jump > 0. || self.speed > 0. {
                    return 19;
                }
                if self.survival && self.stamina < 12. {
                    return 20;
                }
                self.speed = 5.4;
                self.stamina -= 12.;
            }
            5 => return self.collect(p),
            6 => {
                self.scan = self.locate(a, p);
                if self.scan.is_some() {
                    self.gait.scan = 1.;
                    self.gait.reach = 0.;
                }
                if self.scan.is_none() {
                    return 21;
                }
            }
            7 => return self.craft(a),
            8 => self.survival = !self.survival,
            9 => {
                if self.hunger >= 99. && self.stamina >= 99. {
                    return 22;
                }
                if !self.spend([0, 0, 1, 0, 0, 0, 0]) {
                    return 3;
                }
                self.hunger = (self.hunger + 35.).min(100.);
                self.stamina = 100.;
            }
            10 => return self.select(i, c),
            11 => self.ray(c, a as f32 / 10000., b as f32 / 10000.),
            12 => {
                if let Some(l) = &mut self.preview {
                    l.rot = (l.rot + 1) % 4;
                }
            }
            13 => self.snap = !self.snap,
            14 => {
                if let Some(l) = &mut self.preview {
                    l.lift = (l.lift + a.signum()).clamp(0, 6);
                }
            }
            15 => return self.place(p),
            16 => {
                self.preview = None;
                self.revision = self.revision.wrapping_add(1);
            }
            17 => return self.undo(),
            18 => {
                if self.people >= self.capacity() {
                    return 16;
                }
                if !self.spend([0, 0, 2, 0, 0, 0, 0]) {
                    return 3;
                }
                self.people += 1;
            }
            19 => {
                if i >= self.lots.len() {
                    return 31;
                }
                if b > 0 {
                    if self.free() == 0 {
                        return 23;
                    }
                    if self.lots[i].workers >= 3 {
                        return 24;
                    }
                    self.lots[i].workers += 1;
                } else {
                    self.lots[i].workers = (self.lots[i].workers - 1).max(0);
                }
            }
            20 => {
                let Some(&l) = self.lots.get(i) else {
                    return 31;
                };
                if l.level >= 3 || l.route() {
                    return 25;
                }
                if !self.spend(l.upgrade()) {
                    return 3;
                }
                self.lots[i].level += 1;
                self.lots[i].progress = 0.;
            }
            22 => {
                if let Some(l) = self.lots.get_mut(i) {
                    l.style = (l.style + 1) % 3;
                }
            }
            23 => self.turn = (self.turn + std::f32::consts::FRAC_PI_4) % std::f32::consts::TAU,
            25 => {
                if self.stamina < 10. && !self.sprint {
                    return 20;
                }
                self.sprint = !self.sprint
            }
            27 => self.scan = None,
            28 => self.look = 0.,
            36 => {
                if self.subject(i).is_none() {
                    return 29;
                }
                self.look = 0.;
                self.gait.orbit = Some(0.);
                self.watching = Some(i);
            }
            29 => {
                self.watching = None;
                self.look = 0.;
                self.gait.orbit = if self.gait.orbit.is_some() {
                    None
                } else {
                    Some(std::f32::consts::PI + 0.46)
                };
            }
            _ => return 31,
        }
        if matches!(op, 12..=14) {
            self.aim(p);
        }
        0
    }
}
fn return_home(e: &mut Engine) -> i32 {
    let hall = read(|g| g.lots.first().copied());
    let home = hall.map_or([0., 0.], |l| l.at);
    let start = hall.map_or_else(
        || {
            // Face the higher side of a coastal spawn.
            (0..8)
                .map(|i| i as f32 * std::f32::consts::FRAC_PI_4)
                .max_by_key(|&a| (floor(shifted(home, a, 0., 12.)) * 100.) as i32)
                .unwrap()
        },
        Lot::angle,
    );
    for n in 0..128 {
        let a = start + (n % 16) as f32 * std::f32::consts::FRAC_PI_8;
        let q = shifted(
            home,
            a,
            0.,
            if hall.is_none() && n == 0 {
                0.
            } else {
                -9. - (n / 16) as f32 * 2.
            },
        );
        let mut c = Camera {
            yaw: q[0] / 1e5,
            pitch: q[1] / 1e5,
            heading: a.rem_euclid(std::f32::consts::TAU),
            zoom: 512.,
        };
        if !water(q) && e.walk.land(&mut c) {
            e.cam = c;
            return 0;
        }
    }
    26
}
#[no_mangle]
extern "system" fn Java_space_aster_Main_play(_: Ptr, _: Ptr, op: i32, a: i32, b: i32) -> i32 {
    STATE.with_borrow_mut(|e| {
        if op == 0 {
            return read(|g| g.query(a, b, e.cam));
        }
        if (30..=35).contains(&op) {
            return GAME.with_borrow_mut(|g| g.transfer(op, a));
        }
        if op == 1 {
            let first = !enabled();
            GAME.with_borrow_mut(|g| {
                let crest = a.clamp(0, 2) as usize;
                if first {
                    *g = Game::new(crest)
                } else {
                    g.crest = crest;
                    if let Some(l) = g.lots.first_mut() {
                        l.style = crest
                    }
                }
            });
            if first && (!e.walk.active || dist(pos(e.cam), [0., 0.]) > 6500.) {
                return return_home(e);
            }
            return 0;
        }
        if op == 37 {
            e.reading = a != 0;
            GAME.with_borrow_mut(|g| {
                g.gait.reading = a != 0;
                // Reduced motion snaps the rig and the Android close-up together.
                if b != 0 {
                    g.gait.tablet = if a != 0 { 1. } else { 0. };
                }
            });
            if a != 0 {
                e.rig.clear();
            }
            return 0;
        }
        if !enabled() {
            return 31;
        }
        if op == 21 {
            GAME.with_borrow_mut(|g| {
                g.look = 0.;
                g.scan = None;
                g.gait.orbit = None;
            });
            return return_home(e);
        }
        if op == 24 {
            let m = marker();
            e.walk.active = false;
            e.cam = Camera {
                yaw: m[0] / 1e5,
                pitch: m[1] / 1e5,
                zoom: 1.,
                heading: 0.,
            };
            return 0;
        }
        if op == 26 {
            if let Some(t) = read(|g| g.scan) {
                let p = pos(e.cam);
                GAME.with_borrow_mut(|g| g.look = 0.);
                e.cam.heading = (t.at[0] - p[0])
                    .atan2(t.at[1] - p[1])
                    .rem_euclid(std::f32::consts::TAU);
                return 0;
            }
            return 21;
        }
        if !e.walk.active && matches!(op,4..=6|10..=15|29|36) {
            return 27;
        }
        GAME.with_borrow_mut(|g| g.command(op, a, b, e.cam))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn lot(kind: usize, x: f32, z: f32) -> Lot {
        Lot {
            at: [x, z],
            progress: 1.,
            ..Lot::blueprint(kind)
        }
    }
    #[test]
    fn road_graph_and_worker_output() {
        let mut g = Game::new(1);
        g.lots = vec![
            lot(HALL, 0., -40.),
            lot(MILL, 0., -58.),
            lot(ROAD, 0., -45.),
            lot(ROAD, 0., -53.),
        ];
        g.people = 1;
        g.lots[1].workers = 1;
        g.network();
        assert!(g.lots[2].connected && !g.lots[1].connected && !g.lots[3].connected);
        let timber = g.stock[WOOD];
        assert_eq!(g.query(52, WOOD as i32, Camera::default()), 3);
        g.work(12.);
        assert_eq!(g.stock[WOOD], timber + 3);
        g.lots.push(lot(ROAD, 0., -49.));
        g.network();
        assert!(g.lots.iter().all(|l| l.connected));
        assert_eq!(g.query(52, WOOD as i32, Camera::default()), 6);
        g.work(12.);
        assert_eq!(g.stock[WOOD], timber + 9);
        let mut restored = Game::decode(&g.encode()).unwrap();
        assert!(restored.lots.iter().all(|l| l.connected));
        assert_eq!(restored.undo(), 0);
        assert!(!restored.lots[1].connected);
    }
    #[test]
    fn progression_and_save_validation() {
        let mut g = Game::new(0);
        for (k, rank) in [
            (HALL, 1),
            (HOUSE, 1),
            (FARM, 1),
            (MILL, 2),
            (MARKET, 2),
            (SHOP, 3),
            (FACTORY, 3),
            (SCHOOL, 3),
            (HOSPITAL, 4),
            (PALACE, 4),
            (SPIRE, 5),
            (PORT, 6),
        ] {
            let l = lot(k, k as f32 * 12., -12.);
            assert_eq!(g.unlock(l), 0);
            g.lots.push(l);
            assert_eq!(g.rank(), rank);
        }
        let words = g.encode();
        for i in 1..words.len() {
            assert!(Game::decode(&words[..i]).is_none())
        }
        let mut broken = words.clone();
        broken[8] = f32::NAN.to_bits() as i32;
        assert!(Game::decode(&broken).is_none());
        assert_eq!(Game::decode(&words).unwrap().encode(), words);
        g.stock = [0; 7];
        let old = g.encode();
        assert_eq!(g.craft(0), 3);
        assert_eq!(old, g.encode());
    }
    #[test]
    fn harvest_regrowth_and_undo_clear_the_same_root() {
        let mut g = Game::new(0);
        let t = g.locate(1, [0., 0.]).unwrap();
        assert_eq!(t.kind, WOOD);
        assert_eq!(g.collect(t.at), 40);
        assert!(g.hidden(t.at));
        let mut g = Game::decode(&g.encode()).unwrap();
        assert!(g.hidden(t.at));
        let engine = Engine::default();
        for _ in 0..211 {
            g.advance(1., &engine)
        }
        assert!(!g.hidden(t.at));
        g.lots.push(lot(HALL, t.at[0], t.at[1]));
        g.rebuild();
        assert!(g.hidden(t.at));
        assert_eq!(g.undo(), 0);
        assert!(!g.hidden(t.at));
    }
    #[test]
    fn resource_sites_have_finite_salvage_and_equipment() {
        let mut g = Game::new(2);
        for t in g.sites.clone() {
            g.scan = Some(t);
            assert_eq!(g.collect(t.at), 40 + t.kind as i32);
            assert_ne!(g.known & (1 << t.kind), 0);
        }
        assert!(g.locate(4, [0., 0.]).is_none());
        for i in 0..3 {
            assert_eq!(g.craft(i), 0);
            assert_eq!(g.craft(i), 2);
        }
        assert_eq!(g.kit, 7);
        assert_eq!(Game::decode(&g.encode()).unwrap().known, g.known);
    }
    #[test]
    fn docks_need_a_shore_and_entrances_need_space() {
        let mut g = Game::new(1);
        g.lots.push(lot(HALL, 0., -10.));
        assert_eq!(g.validate(&mut lot(DOCK, 0., 14.), [0., 0.], false), 0);
        assert_eq!(g.validate(&mut lot(DOCK, 0., -22.), [0., 0.], false), 10);
        assert_eq!(g.validate(&mut lot(HOUSE, 0., 24.), [0., 0.], false), 9);
        assert_eq!(g.validate(&mut lot(HOUSE, 0., -16.), [0., 0.], false), 14);
        assert_eq!(g.validate(&mut lot(ROAD, 0., -15.), [0., 0.], false), 0);
    }
    #[test]
    fn swimming_jump_and_frozen_time() {
        reset();
        let mut e = Engine::default();
        e.cam.zoom = 512.;
        e.walk.active = true;
        GAME.with_borrow_mut(|g| {
            *g = Game::new(1);
            g.stick = [0., 1.];
            g.sprint = true;
        });
        for _ in 0..40 {
            step(&mut e, 100.);
        }
        assert!(read(|g| g.wet));
        assert!(e.cam.pitch > 0.0001);
        let before = e.cam;
        let words = read(Game::encode);
        step(&mut e, 0.);
        assert_eq!(before, e.cam);
        assert_eq!(read(Game::encode), words);
        reset();
    }
}
