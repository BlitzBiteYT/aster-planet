// Universe 734. A permanent address excludes generator version and stream.
use crate::world;
use std::{borrow::Cow, cell::RefCell, sync::Arc};
pub use world::{cover, option, supported, temperature, CUSTOM};
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Body {
    pub x: i32,
    pub y: i32,
    pub slot: i32,
}
pub const HOME: Body = Body {
    x: 0,
    y: 0,
    slot: 0,
};

fn mix(mut n: u64) -> u64 {
    n = n.wrapping_add(0x9e3779b97f4a7c15);
    n = (n ^ (n >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    n = (n ^ (n >> 27)).wrapping_mul(0x94d049bb133111eb);
    n ^ (n >> 31)
}
impl Body {
    // Two signed 24-bit coordinates and an 8-bit body slot.
    // Siblings share a sun and dust plane. Moon spacing and size follow the
    // slot so the four destinations have distinct silhouettes at a glance.
    pub fn system(self) -> [f32; 3] {
        let seed = Body { slot: 0, ..self }.seed(2, 6);
        [
            (seed % 4) as f32,
            ((seed >> 8) & 255) as f32 / 255.,
            self.slot as f32,
        ]
    }
    pub fn id(self) -> u64 {
        ((self.x as u64 & 0xffffff) << 32) | ((self.y as u64 & 0xffffff) << 8) | self.slot as u64
    }
    pub fn valid(self) -> bool {
        (-8388608..8388608).contains(&self.x)
            && (-8388608..8388608).contains(&self.y)
            && (0..4).contains(&self.slot)
    }
    pub fn seed(self, version: i32, stream: u32) -> u32 {
        if self == HOME && version == 1 && stream <= 2 {
            return 734;
        }
        // A change in day length or weather must not shuffle the landscape.
        let version = if version >= CUSTOM { CUSTOM } else { version };
        mix(mix(734 ^ self.id()) ^ ((version as u64) << 32) ^ stream as u64) as u32
    }
}
type Bytes = Cow<'static, [u8]>;
pub struct Planet {
    pub body: Body,
    pub version: i32,
    pub width: usize,
    pub size: usize,
    pub map: Bytes,
    pub relief: Bytes,
    pub climate: Bytes,
    pub clouds: Bytes,
    pub isles: Bytes,
    pub river: &'static [u8],
    pub plants: u32,
}
macro_rules! baked {
    ($name:literal) => {
        include_bytes!(concat!(env!("OUT_DIR"), $name)).as_slice()
    };
}
pub const RIDGES: &[u8] = baked!("/ridges");
impl Planet {
    pub fn climate_width(&self) -> usize {
        if self.version == 1 {
            256
        } else {
            512
        }
    }
    pub fn biome(&self) -> u32 {
        if self.version >= CUSTOM {
            return [0, 4, 1, 6, 0, 3, 5][temperature(self.version) as usize];
        }
        self.body.seed(self.version, 1) % if self.version == 1 { 6 } else { 8 }
    }
    pub fn starter() -> Self {
        Self {
            body: HOME,
            version: 1,
            width: 2048,
            size: 1024,
            map: baked!("/map").into(),
            relief: baked!("/relief").into(),
            climate: baked!("/climate").into(),
            clouds: baked!("/clouds").into(),
            isles: baked!("/isles").into(),
            river: baked!("/river"),
            plants: 734,
        }
    }
    pub fn generate(body: Body, version: i32, cancel: impl Fn() -> bool) -> Option<Self> {
        if !body.valid() || !supported(version) {
            return None;
        }
        if body == HOME {
            return (version == 1).then(Self::starter);
        }
        // A low-cost spherical atlas first. The detailed landing replaces the
        // inner 20 km, with the same blend as the baked starter.
        let seed = body.seed(version, 0);
        let weather = body.seed(version, 1);
        let sea = [0., 0.14, 0., -0.14][option(version, 7)];
        let terrain = [1., 0.56, 1., 1.45][option(version, 3)];
        let map = world::world_map(512, 256, seed, sea, terrain).into();
        if cancel() {
            return None;
        }
        let relief = world::world_relief(512, 256, seed, sea, terrain).into();
        if cancel() {
            return None;
        }
        let clouds = world::clouds(weather).into();
        if cancel() {
            return None;
        }
        let plants = body.seed(version, 2);
        let climate = world::foreign_climate(weather, version, plants).into();
        let isles = if version == 1 {
            world::landing(seed, &cancel)
        } else {
            world::wildlands(seed, &cancel, sea, terrain)
        }?
        .into();
        Some(Self {
            body,
            version,
            width: 512,
            size: 512,
            map,
            relief,
            climate,
            clouds,
            isles,
            river: &[0; world::drainage::ROWS * 16],
            plants,
        })
    }
    pub fn layers(&self) -> [(&[u8], usize, usize); 7] {
        [
            (self.map.as_ref(), self.width, self.width / 2),
            (self.relief.as_ref(), self.width, self.width / 2),
            (RIDGES, 512, 512),
            (
                self.climate.as_ref(),
                self.climate_width(),
                self.climate_width(),
            ),
            (self.clouds.as_ref(), 512, 512),
            (self.isles.as_ref(), self.size, self.size),
            (self.river, 1, world::drainage::ROWS),
        ]
    }
}
// Like the engine, the active binding is local to one GL thread. Chunk workers
// inherit an immutable snapshot and never observe a later travel request.
thread_local! {static CURRENT:RefCell<Arc<Planet>>=RefCell::new(Arc::new(Planet::starter()));}
pub fn bind(p: Arc<Planet>) {
    CURRENT.with(|v| v.replace(p));
}
pub fn read<T>(f: impl FnOnce(&Planet) -> T) -> T {
    CURRENT.with_borrow(|p| f(p))
}
pub fn snapshot() -> Arc<Planet> {
    CURRENT.with_borrow(Arc::clone)
}
pub fn home() -> bool {
    read(|p| p.body == HOME)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn system_replay_in_reverse_order() {
        let table: Vec<_> = (0..100)
            .flat_map(|x| {
                (0..4).map(move |slot| Body {
                    x: x - 50,
                    y: 2 * x - 19,
                    slot,
                })
            })
            .map(|b| (b, b.id(), b.seed(2, 0), b.system()))
            .collect();
        let mut ids = std::collections::HashSet::new();
        for &(b, id, terrain, system) in table.iter().rev() {
            assert!(ids.insert(b.id()));
            assert_eq!((b.id(), b.seed(2, 0), b.system()), (id, terrain, system));
            let sibling = Body {
                slot: (b.slot + 1) % 4,
                ..b
            }
            .system();
            assert_eq!(&system[..2], &sibling[..2]);
            assert_ne!(system[2], sibling[2]);
        }
    }
    #[test]
    fn permanent_addresses_and_separate_streams() {
        let b = Body {
            x: -1,
            y: 2,
            slot: 3,
        };
        assert_eq!(b.id(), 0xffffff00000203);
        assert_eq!(HOME.seed(1, 0), 734);
        // Pin the complete v1 hash contract, including reserved villages,
        // names and the surface palette, on both 32 and 64 bit targets.
        assert_eq!(
            [0, 1, 2, 3, 4, 5].map(|k| b.seed(1, k)),
            [2440100398, 1417181615, 1994836532, 1985778598, 1213309708, 244500760]
        );
        let mut seeds = std::collections::HashSet::new();
        for i in 0..5 {
            assert!(seeds.insert(b.seed(1, i)));
            assert_ne!(b.seed(1, i), b.seed(2, i));
        }
        assert!(Planet::generate(b, 3, || false).is_none());
    }
}

#[cfg(test)]
#[test]
fn custom_recipes() {
    for t in 1..=6 {
        let v = CUSTOM | t | 0x7ff8;
        assert!(supported(v));
        assert_eq!(temperature(v), t);
        assert_eq!(option(v, 11), 3);
        assert_eq!(HOME.seed(v, 0), HOME.seed(CUSTOM | t, 0));
    }
    assert!(!supported(CUSTOM | 7));
    assert!(!supported(3));
    assert!(cover(CUSTOM | 3 | 96, 0.3) > cover(CUSTOM | 3 | 32, 0.3));
}
