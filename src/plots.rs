use super::*;
pub const HALL: usize = 0;
pub const HOUSE: usize = 1;
pub const FARM: usize = 2;
pub const MILL: usize = 3;
pub const ROAD: usize = 4;
pub const BRIDGE: usize = 5;
pub const DOCK: usize = 6;
pub const TENT: usize = 7;
pub const STORE: usize = 8;
pub const FIRE: usize = 9;
pub const STEPS: usize = 10;
pub const TUNNEL: usize = 11;
pub const MARKET: usize = 12;
pub const SHOP: usize = 13;
pub const FACTORY: usize = 14;
pub const SCHOOL: usize = 15;
pub const HOSPITAL: usize = 16;
pub const PALACE: usize = 17;
pub const SPIRE: usize = 18;
pub const PORT: usize = 19;
pub const COUNT: usize = 20;
pub fn site_radius(k: usize) -> f32 {
    match k {
        HERD => 4.,
        RUIN => 3.,
        CAVE => 4.,
        EMPTY => 6.,
        _ => 1.,
    }
}
#[derive(Clone, Copy, Default, Debug)]
pub struct Lot {
    pub at: Pos,
    pub kind: usize,
    pub rot: i32,
    pub lift: i32,
    pub y: f32,
    pub level: i32,
    pub workers: i32,
    pub style: usize,
    pub progress: f32,
    pub connected: bool,
}
impl Lot {
    pub fn blueprint(kind: usize) -> Self {
        Self {
            kind,
            level: 1,
            ..Default::default()
        }
    }
    pub fn route(self) -> bool {
        matches!(self.kind, ROAD | BRIDGE | STEPS | DOCK | TUNNEL)
    }
    pub fn angle(self) -> f32 {
        self.rot as f32 * std::f32::consts::FRAC_PI_2
    }
    pub fn size(self) -> Pos {
        match self.kind {
            HALL => [4., 3.],
            HOUSE => [3., 2.5],
            FARM => [4., 4.],
            MILL => [2.5, 2.5],
            ROAD => [1., 2.],
            STEPS => [1., 2.],
            TUNNEL => [2., 3.],
            BRIDGE | DOCK => [1.5, 5.],
            TENT => [2., 2.],
            STORE => [2., 1.5],
            FIRE => [1., 1.],
            SPIRE => [2., 2.],
            PORT | PALACE => [5., 4.],
            _ => [3.5, 3.],
        }
    }
    pub fn extent(self) -> Pos {
        let [w, d] = self.size();
        if self.rot % 2 == 0 {
            [w, d]
        } else {
            [d, w]
        }
    }
    fn gap(self, b: Self) -> Pos {
        let [w, d] = self.extent();
        let [u, v] = b.extent();
        [
            (self.at[0] - b.at[0]).abs() - w - u,
            (self.at[1] - b.at[1]).abs() - d - v,
        ]
    }
    fn blocks_door(self, b: Self) -> bool {
        if self.route() || b.route() || matches!(self.kind, FARM | FIRE | SPIRE) {
            return false;
        }
        let p = shifted(self.at, self.angle(), 0., -self.size()[1] - 1.);
        let [w, d] = b.extent();
        (p[0] - b.at[0]).abs() < w + 0.9 && (p[1] - b.at[1]).abs() < d + 0.9
    }
    pub fn cost(self) -> Stock {
        // Wood, stone, food, iron, crystals, herbs, rare minerals.
        match self.kind {
            HALL => [0; 7],
            HOUSE => [8, 4, 0, 0, 0, 0, 0],
            FARM => [5, 2, 0, 0, 0, 0, 0],
            MILL => [8, 5, 0, 2, 0, 0, 0],
            ROAD => [0, 1, 0, 0, 0, 0, 0],
            BRIDGE => [5, 2, 0, 0, 0, 0, 0],
            DOCK => [6, 1, 0, 1, 0, 0, 0],
            TENT => [3, 0, 0, 0, 0, 0, 0],
            STORE => [4, 2, 0, 0, 0, 0, 0],
            FIRE => [1, 2, 0, 0, 0, 0, 0],
            STEPS => [1, 2, 0, 0, 0, 0, 0],
            TUNNEL => [1, 5, 0, 0, 0, 0, 0],
            MARKET => [8, 5, 2, 1, 0, 0, 0],
            SHOP => [7, 6, 0, 2, 0, 0, 0],
            FACTORY => [8, 9, 0, 5, 0, 0, 0],
            SCHOOL => [6, 6, 0, 2, 2, 0, 0],
            HOSPITAL => [6, 7, 0, 1, 0, 2, 0],
            PALACE => [14, 15, 0, 5, 3, 0, 1],
            SPIRE => [0, 10, 0, 2, 2, 0, 0],
            _ => [20, 12, 0, 10, 5, 0, 3],
        }
    }
    pub fn required(self) -> i32 {
        match self.kind {
            MARKET | SHOP => 2,
            FACTORY | SCHOOL | HOSPITAL => 3,
            PALACE | SPIRE => 4,
            PORT => 5,
            _ => 1,
        }
    }
    pub fn upgrade(self) -> Stock {
        [4 * self.level, 3 * self.level, 0, self.level, 0, 0, 0]
    }
    pub fn deck_at(self, p: Pos) -> f32 {
        let [x, z] = self.at;
        let along = (p[0] - x) * self.angle().sin() + (p[1] - z) * self.angle().cos();
        let step = match self.kind {
            STEPS => (along * 2. + 4.).floor().clamp(0., 7.) * 0.18,
            BRIDGE => 0.56 * (1. - (along / 5.).powi(2)),
            _ => 0.,
        };
        if matches!(self.kind, ROAD | TUNNEL) {
            floor(p) + 0.10 + self.lift as f32 * 0.25
        } else {
            self.y + step
        }
    }
}
impl Game {
    pub fn deck(&self, p: Pos) -> Option<f32> {
        self.lots.iter().find_map(|l| {
            let [w, d] = l.extent();
            ((l.route() || l.kind == FARM)
                && (p[0] - l.at[0]).abs() <= w
                && (p[1] - l.at[1]).abs() <= d)
                .then(|| l.deck_at(p))
        })
    }
    pub fn rank(&self) -> i32 {
        let has = |k| self.lots.iter().any(|l| l.kind == k);
        if !has(HALL) {
            0
        } else if !has(HOUSE) || !has(FARM) || !has(MILL) {
            1
        } else if !has(SHOP) || !has(MARKET) {
            2
        } else if !has(FACTORY) || !has(SCHOOL) || !has(HOSPITAL) {
            3
        } else if !has(PALACE) || !has(SPIRE) {
            4
        } else if !has(PORT) {
            5
        } else {
            6
        }
    }
    pub fn capacity(&self) -> i32 {
        self.lots
            .iter()
            .map(|l| match l.kind {
                HALL => 2,
                HOUSE => 3 * l.level,
                TENT => l.level,
                _ => 0,
            })
            .sum::<i32>()
            .min(20)
    }
    pub fn free(&self) -> i32 {
        self.people - self.lots.iter().map(|l| l.workers).sum::<i32>()
    }
    // A service route must reach the hall. Adjoining buildings don't transmit
    // connectivity. Flood only across roads, crossings and the quay.
    pub fn network(&mut self) {
        for l in &mut self.lots {
            l.connected = l.kind == HALL;
        }
        let mut q = if self.lots.is_empty() {
            vec![]
        } else {
            vec![self.lots[0]]
        };
        while let Some(a) = q.pop() {
            for l in &mut self.lots {
                if l.connected || (a.kind == HALL && !l.route()) {
                    continue;
                }
                let [x, z] = a.gap(*l);
                if x.max(0.).hypot(z.max(0.)) <= 1.65 {
                    l.connected = true;
                    if l.route() {
                        q.push(*l)
                    }
                }
            }
        }
    }
    pub fn work(&mut self, dt: f32) {
        let free = self.free() as f32;
        for l in &mut self.lots {
            l.progress =
                (l.progress + dt * (1. + free * 0.4 + l.workers as f32 * 0.6) / 3.2).min(1.);
        }
        self.production += dt;
        if self.production < 12. {
            return;
        }
        self.production -= 12.;
        self.add(self.output());
    }
    // The tablet reports the same gross yield that work() will collect if
    // staffing, construction and connections stay unchanged.
    pub fn output(&self) -> Stock {
        let mut incoming = [0; 7];
        let trade = self.lots.iter().any(|l| l.kind == DOCK && l.connected);
        for l in &self.lots {
            if l.progress < 1. || l.workers == 0 {
                continue;
            }
            let n = l.workers * l.level * if l.connected { 2 } else { 1 };
            match l.kind {
                MILL => incoming[WOOD] += 3 * n,
                FARM => {
                    incoming[FOOD] += 3 * n;
                    incoming[HERB] += n;
                }
                SHOP => {
                    incoming[STONE] += 2 * n;
                    incoming[IRON] += n;
                }
                HALL | STORE => incoming[STONE] += n,
                FACTORY => {
                    incoming[IRON] += 2 * n;
                    incoming[ORE] += n;
                }
                SCHOOL | SPIRE => incoming[CRYSTAL] += n,
                MARKET | DOCK => {
                    incoming[WOOD] += n;
                    incoming[IRON] += n;
                    if trade {
                        incoming[CRYSTAL] += n;
                    }
                }
                HOSPITAL => incoming[HERB] += 2 * n,
                _ => incoming[FOOD] += n,
            }
        }
        incoming
    }
    pub fn unlock(&self, l: Lot) -> i32 {
        if l.kind == HALL && !self.lots.is_empty() {
            return 4;
        }
        if l.kind != HALL && self.lots.is_empty() {
            return 5;
        }
        if l.kind != HALL && self.rank() < l.required() {
            return 6;
        }
        0
    }
    pub fn validate(&self, l: &mut Lot, here: Pos, check_cost: bool) -> i32 {
        let [x, z] = l.at;
        let [w, d] = l.extent();
        let mut lo = f32::MAX;
        let mut hi = f32::MIN;
        let mut wet = 0;
        for i in -1..=1 {
            for j in -1..=1 {
                let p = [x + w * i as f32, z + d * j as f32];
                let h = floor(p);
                lo = lo.min(h);
                hi = hi.max(h);
                if water(p) {
                    wet += 1
                }
            }
        }
        l.y = hi + 0.12 + l.lift as f32 * 0.25;
        if l.kind == STEPS {
            let a = shifted(l.at, l.angle(), 0., -2.);
            l.y = floor(a) + 0.12 + l.lift as f32 * 0.25;
        }
        if x.hypot(z) > 6500. || dist(l.at, here) > 38. {
            return 7;
        }
        if self.lots.first().is_some_and(|a| dist(a.at, l.at) > 320.) {
            return 8;
        }
        if !matches!(l.kind, DOCK | BRIDGE) && wet > 0 {
            return 9;
        }
        if l.kind == DOCK && (wet == 0 || wet == 9) {
            return 10;
        }
        if l.kind == BRIDGE && wet == 9 {
            return 28;
        }
        if hi - lo > if l.route() { 2.1 } else { 3.0 } {
            return 11;
        }
        if !l.route() && (x - here[0]).abs() < w + 0.7 && (z - here[1]).abs() < d + 0.7 {
            return 12;
        }
        if planet::home()
            && river::LODGES
                .iter()
                .any(|[a, b, r]| (x - a).abs() < w + 1.6 * r && (z - b).abs() < d + 1.6 * r)
        {
            return 13;
        }
        for t in &self.sites {
            let r = site_radius(t.kind);
            if (x - t.at[0]).abs() < w + r && (z - t.at[1]).abs() < d + r {
                return 13;
            }
        }
        for &b in &self.lots {
            let [u, v] = l.gap(b);
            if u < -0.005 && v < -0.005 {
                return 13;
            }
            if l.blocks_door(b) || b.blocks_door(*l) {
                return 14;
            }
        }
        // Keep the entrance on usable land. Roads can run up to a doorway.
        if !l.route() && !matches!(l.kind, FARM | FIRE | SPIRE) {
            let door = shifted(l.at, l.angle(), 0., -l.size()[1] - 0.9);
            if water(door) {
                return 14;
            }
        }
        if self.lots.len() >= 96 {
            return 18;
        }
        let lock = self.unlock(*l);
        if lock != 0 {
            return lock;
        }
        if check_cost && self.stock.iter().zip(l.cost()).any(|(a, b)| *a < b) {
            return 3;
        }
        0
    }
    pub fn aim(&mut self, here: Pos) {
        if let Some(mut l) = self.preview {
            l.at = if self.snap {
                self.cursor.map(f32::round)
            } else {
                self.cursor
            };
            self.revision = self.revision.wrapping_add(1);
            self.reason = self.validate(&mut l, here, true);
            self.preview = Some(l);
        }
    }
    pub fn select(&mut self, k: usize, c: Camera) -> i32 {
        if k >= COUNT {
            return 31;
        }
        let mut l = Lot::blueprint(k);
        let lock = self.unlock(l);
        if lock != 0 {
            return lock;
        }
        let here = pos(c);
        self.turn = 0.;
        let a = c.heading;
        l.rot = ((a / std::f32::consts::FRAC_PI_2).round() as i32).rem_euclid(4);
        self.cursor = shifted(here, a, 0., 10.);
        self.preview = Some(l);
        self.aim(here);
        if self.reason != 0 && self.reason != 3 {
            for d in [10., 15., 6., 20.] {
                for i in [0., 1., -1., 2., -2., 3., -3.] {
                    self.cursor = shifted(here, a, i * 4., d);
                    self.aim(here);
                    if matches!(self.reason, 0 | 3) {
                        return 0;
                    }
                }
            }
            self.cursor = shifted(here, a, 0., 10.);
            self.aim(here);
        }
        0
    }
    // Inverse of projectLocal at the construction camera's fixed pitch.
    // A coarse ray walk brackets the first surface hit, then bisect.
    pub fn ray(&mut self, c: Camera, u: f32, v: f32) {
        if self.preview.is_none() {
            return;
        }
        let p = pos(c);
        let a = c.heading + self.turn;
        let q = shifted(p, a, 0., -8.);
        let top = self.deck(p).unwrap_or_else(|| floor(p)) + 32.;
        let (s, t) = 1.06_f32.sin_cos();
        let point = |r| shifted(q, a, r * u, r * (t + v * s));
        let under = |r| top - r * (s - v * t) <= floor(point(r));
        let mut end = 1.;
        while end < 100. && !under(end) {
            end += 1.;
        }
        let mut start = end - 1.;
        for _ in 0..10 {
            let m = (start + end) * 0.5;
            if under(m) {
                end = m
            } else {
                start = m
            }
        }
        self.cursor = point(end);
        self.aim(p)
    }
    pub fn place(&mut self, p: Pos) -> i32 {
        self.aim(p);
        let Some(mut l) = self.preview else { return 31 };
        if self.reason != 0 {
            return self.reason;
        }
        if !self.spend(l.cost()) {
            return 3;
        }
        l.style = self.crest;
        self.lots.push(l);
        self.network();
        self.rebuild();
        self.scan = None;
        if l.route() {
            self.cursor = shifted(l.at, l.angle(), 0., 2. * l.size()[1]);
            self.aim(p);
        } else {
            self.preview = None
        }
        0
    }
    pub fn undo(&mut self) -> i32 {
        let Some(l) = self.lots.last().copied() else {
            return 15;
        };

        let beds = self.lots[..self.lots.len() - 1]
            .iter()
            .map(|l| match l.kind {
                HALL => 2,
                HOUSE => 3 * l.level,
                TENT => l.level,
                _ => 0,
            })
            .sum::<i32>();
        if self.people > beds {
            return 16;
        }
        self.lots.pop();
        self.add(l.cost());
        for level in 1..l.level {
            self.add(Lot { level, ..l }.upgrade());
        }
        self.network();
        self.rebuild();
        self.preview = None;
        self.scan = None;
        0
    }
}
