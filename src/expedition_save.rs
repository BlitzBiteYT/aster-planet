// Fixed-width, bounded words in the atlas CRC envelope. No generated data,
// touch state, pending blueprint or camera offset crosses a planet swap.
use super::*;
struct Reader<'a>(std::slice::Iter<'a, i32>);
impl Reader<'_> {
    fn n(&mut self, max: i32) -> Option<i32> {
        self.0.next().copied().filter(|n| (0..=max).contains(n))
    }
    fn f(&mut self, lo: f32, hi: f32) -> Option<f32> {
        let n = f32::from_bits(*self.0.next()? as u32);
        (lo..=hi).contains(&n).then_some(n)
    }
    fn at(&mut self) -> Option<Pos> {
        Some([self.f(-315000., 315000.)?, self.f(-158000., 158000.)?])
    }
}
impl Game {
    pub(super) fn encode(&self) -> Vec<i32> {
        if !self.active {
            return Vec::new();
        }
        let f = |v: f32| v.to_bits() as i32;
        let mut w = vec![
            1,
            self.crest as i32,
            self.third as i32,
            self.survival as i32,
            self.snap as i32,
            self.kit,
            self.people,
            self.known,
            f(self.stamina),
            f(self.hunger),
            f(self.production),
        ];
        w.extend(self.stock);
        w.push(self.lots.len() as i32);
        for l in &self.lots {
            w.extend([
                l.kind as i32,
                f(l.at[0]),
                f(l.at[1]),
                f(l.y),
                l.rot,
                l.lift,
                l.level,
                l.workers,
                l.style as i32,
                f(l.progress),
            ]);
        }
        w.push(self.harvested.len() as i32);
        for (t, time) in &self.harvested {
            w.extend([t.kind as i32, f(t.at[0]), f(t.at[1]), f(*time)]);
        }
        w
    }
    pub(super) fn decode(data: &[i32]) -> Option<Self> {
        if data.is_empty() {
            return Some(Self::default());
        }
        let mut r = Reader(data.iter());
        if r.n(1)? != 1 {
            return None;
        }
        let mut g = Game::new(r.n(2)? as usize);
        g.third = r.n(1)? != 0;
        g.survival = r.n(1)? != 0;
        g.snap = r.n(1)? != 0;
        g.kit = r.n(7)?;
        g.people = r.n(20)?;
        g.known = r.n(8191)?;
        g.stamina = r.f(0., 100.)?;
        g.hunger = r.f(0., 100.)?;
        g.production = r.f(0., 12.)?;
        for item in &mut g.stock {
            *item = r.n(99999)?;
        }
        for i in 0..r.n(96)? {
            let l = Lot {
                kind: r.n(COUNT as i32 - 1)? as usize,
                at: r.at()?,
                y: r.f(0., 5000.)?,
                rot: r.n(3)?,
                lift: r.n(6)?,
                level: r.n(3)?,
                workers: r.n(3)?,
                style: r.n(2)? as usize,
                progress: r.f(0., 1.)?,
                connected: false,
            };
            if (i == 0) != (l.kind == HALL) || l.level == 0 || l.at[0].hypot(l.at[1]) > 6501. {
                return None;
            }
            g.lots.push(l);
        }
        for _ in 0..r.n(512)? {
            g.harvested.push((
                Target {
                    kind: r.n(2)? as usize,
                    at: r.at()?,
                },
                r.f(0., 420.)?,
            ));
        }
        if r.0.next().is_some() || g.free() < 0 || g.people > g.capacity() {
            return None;
        }
        g.network();
        g.rebuild();
        Some(g)
    }
    pub(super) fn transfer(&mut self, op: i32, a: i32) -> i32 {
        match op {
            30 => {
                self.words = self.encode();
                self.words.len() as i32
            }
            31 => self.words.get(a as usize).copied().unwrap_or(0),
            32 => {
                self.words.clear();
                0
            }
            33 if self.words.len() < 4096 => {
                self.words.push(a);
                0
            }
            34 => {
                if let Some(mut g) = Self::decode(&self.words) {
                    g.revision = self.revision.wrapping_add(1);
                    *self = g;
                    0
                } else {
                    -1
                }
            }
            _ => -1,
        }
    }
}
