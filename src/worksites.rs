// Place each resident relative to a fixed workplace. The position, role and
// phase are independent of the camera, culling and draw order.
use super::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Role {
    #[default]
    Founder,
    Builder,
    Grower,
    Hauler,
}
use Role::*;
// Work and movement weights. The same rig draws the player and every worker.
#[derive(Clone, Copy, Default)]
pub struct Pose {
    pub role: Role,
    pub time: f32,
    pub phase: f32,
    pub pace: f32,
    pub run: f32,
    pub air: f32,
    pub rise: f32,
    pub land: f32,
    pub swim: f32,
    pub bend: f32,
    pub carry: f32,
    pub scan: f32,
    pub tablet: f32,
    pub look: f32,
    pub turn: f32,
    pub drift: f32,
    pub wind: f32,
    pub reach: f32,
    pub work: f32,
    pub crest: usize,
}
pub fn smooth(x: f32) -> f32 {
    let f = x.clamp(0., 1.);
    f * f * (3. - 2. * f)
}
pub fn pulse(t: f32, attack: f32, release: f32) -> f32 {
    smooth(t / attack) * smooth((1. - t) / release)
}

fn occupation(l: Lot) -> Role {
    if l.progress < 1. {
        return Builder;
    }
    match l.kind {
        FARM | HOSPITAL => Grower,
        MILL | STORE | MARKET | DOCK | FACTORY | PORT | ROAD => Hauler,
        _ => Builder,
    }
}
impl Game {
    fn ground(&self, p: Pos) -> f32 {
        self.deck(p).unwrap_or_else(|| floor(p))
    }
    fn safe(&self, at: Pos, owner: usize) -> bool {
        let g = self;
        if water(at) && g.deck(at).is_none() {
            return false;
        }
        !g.lots.iter().enumerate().any(|(j, b)| {
            if j == owner || b.route() {
                return false;
            }
            let [w, d] = b.extent();
            (at[0] - b.at[0]).abs() < w + 0.37 && (at[1] - b.at[1]).abs() < d + 0.37
        })
    }
    fn station(&self, index: usize, id: i32, n: i32) -> (Pos, f32) {
        let l = self.lots[index];
        let [w, d] = l.size();
        if l.kind == FARM && l.progress == 1. {
            return (
                shifted(
                    l.at,
                    l.angle(),
                    (id as f32 - (n - 1) as f32 * 0.5) * 2.,
                    -d + 0.709,
                ),
                l.angle(),
            );
        }
        // Work along the facade first, then check the other three edges.
        for k in 0..4 {
            let side = (id / 3 + k) % 4;
            let a = l.angle() + side as f32 * FRAC_PI_2;
            let (span, depth) = if side % 2 == 0 { (w, d) } else { (d, w) };
            let lane = [-0.58, 0.58, 0.][(id % 3) as usize] * span;
            let at = shifted(l.at, a, lane, -depth - 1.04 - (id / 12) as f32 * 1.7);
            if self.safe(at, index) {
                return (at, a);
            }
        }
        (shifted(l.at, l.angle(), 0., -d - 0.52), l.angle())
    }
    pub fn residents(&self, eye: Option<Pos>, mut emit: impl FnMut(usize, Pose, Pos, f32, f32)) {
        let g = self;
        let project = g.lots.iter().rposition(|l| l.progress < 1.).unwrap_or(0);
        for (i, &l) in g.lots.iter().enumerate() {
            let total = l.workers + if i == project { g.free() } else { 0 };
            if total == 0 || eye.is_some_and(|p| dist(p, l.at) > 112.) {
                continue;
            }
            for j in 0..total {
                let role = if j >= l.workers {
                    Builder
                } else {
                    occupation(l)
                };
                let seed = (i * 31 + j as usize * 17) as f32 * 1.749;
                let time = g.tick + seed.rem_euclid(11.);
                let scale = match role {
                    Builder => 0.886,
                    Grower => 0.861,
                    Hauler => 0.934,
                    _ => 1.,
                } + 0.019 * seed.cos();
                let (home, inward) = self.station(i, j, total);
                let mut at = home;
                let mut yaw = inward;
                let mut p = Pose {
                    role,
                    time,

                    ..Default::default()
                };
                let cycle = (time * (1. + 0.041 * seed.sin())).rem_euclid(9.);
                match role {
                    Builder => {
                        // Present the frame across the site, keeping the hands clear of the wall.
                        yaw += if j % 2 == 0 { 1.203 } else { -1.203 };
                        let active = if l.progress < 1. {
                            1.
                        } else {
                            smooth(cycle / 0.82) * smooth((7.2 - cycle) / 0.88)
                        };
                        p.bend = active;
                        let strike = (0.5 + 0.5 * (time * 6.85).sin()).powf(1.5);
                        p.work = if active > 0.05 {
                            0.001 + active * strike
                        } else {
                            0.
                        };
                        p.look = active * (0.321 - 0.14 * strike);
                        p.turn = (1. - active) * (time * 1.34).sin() * 0.62;
                    }
                    Grower => {
                        let pick = smooth((cycle - 0.65) / 1.21) * smooth((6.11 - cycle) / 1.17);
                        p.bend = pick * (0.938 + 0.061 * (time * 5.2).sin());
                        p.work = 0.5 + 0.5 * (time * 5.2).sin();
                        p.carry = 1. - pick;
                        yaw += 1.01 + 1.29 * smooth((p.carry - 0.37) / 0.63);
                        p.turn = 0.17 * (time * 2.).sin();
                        p.look = 0.23 + 0.13 * pick;
                    }
                    Hauler => {
                        // Lift at the stockpile, carry to the delivery point,
                        // set down and turn before the return leg.
                        let span = if j % 2 == 0 { -1. } else { 1. };
                        let mut length = 3.28;
                        for k in 1..=8 {
                            let q = shifted(home, inward, 0., -0.41 * k as f32);
                            if !self.safe(q, i) || (self.ground(q) - self.ground(home)).abs() > 1.45
                            {
                                length = 0.41 * (k - 1) as f32;
                                break;
                            }
                        }
                        let out = smooth((cycle - 1.3) / 2.61);
                        let back = smooth((cycle - 5.85) / 2.61);
                        let distance = length * (out - back);
                        at = shifted(home, inward, 0., -distance);
                        yaw += span
                            * PI
                            * (smooth((cycle - 0.51) / 0.88) - smooth((cycle - 5.13) / 0.88));
                        let carry = smooth(cycle / 0.71) * smooth((4.47 - cycle) / 0.59)
                            + smooth((cycle - 4.47) / 0.66) * smooth((9. - cycle) / 0.58);
                        p.pace = (length * 0.87).min(1.)
                            * (pulse((cycle - 1.3) / 2.61, 0.24, 0.24)
                                + pulse((cycle - 5.85) / 2.61, 0.24, 0.24));
                        p.phase = TAU * length * (out + back) / (scale * 1.51);
                        p.carry = carry;
                        p.bend = (1. - carry) * 0.95;
                        p.look = 0.23 * (1. - carry);
                    }
                    Founder => unreachable!(),
                }
                if g.walking && dist(at, g.feet) < 3.7 && p.bend < 0.35 {
                    let angle = (g.feet[0] - at[0]).atan2(g.feet[1] - at[1]);
                    p.turn = delta(yaw, angle).clamp(-0.71, 0.71)
                        * smooth((3.7 - dist(at, g.feet)) / 1.1);
                }
                emit(i, p, at, yaw, scale);
            }
        }
    }
}

impl Game {
    // Resolve from exactly the same phase and workplace as the renderer.
    pub(super) fn subject(&self, index: usize) -> Option<(Pos, f32, f32)> {
        let mut focus = None;
        let l = self.lots.get(index)?;
        self.residents(Some(l.at), |i, p, at, _, scale| {
            if i == index && focus.is_none() {
                let angle = l.angle()
                    + match p.role {
                        Builder => -1.025,
                        Grower => -0.356,
                        _ => -0.49,
                    };
                focus = Some((at, angle, scale * (0.944 - 0.154 * p.bend)));
            }
        });
        focus
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn assignment_and_camera_use_identical_work_cycles() {
        let mut g = Game::new(0);
        for (i, kind) in [HALL, FARM, MILL].into_iter().enumerate() {
            g.lots.push(Lot {
                at: [i as f32 * 13. - 13., -20.],
                progress: 1.,
                workers: 1,
                ..Lot::blueprint(kind)
            });
        }
        g.people = 3;
        let mut actions = [false; 3];
        for frame in 0..90 {
            g.tick = frame as f32 * 0.1;
            let mut n = 0;
            g.residents(None, |i, p, at, _, _| {
                n += 1;
                assert_eq!(p.role, [Builder, Grower, Hauler][i]);
                assert_eq!(g.subject(i).unwrap().0, at);
                actions[i] |= match p.role {
                    Builder => p.bend > 0.95 && p.work > 0.82,
                    Grower => p.carry < 0.05 && p.bend > 0.85,
                    Hauler => p.pace > 0.8 && p.carry > 0.95,
                    _ => false,
                };
            });
            assert_eq!(n, 3);
        }
        assert_eq!(actions, [true; 3]);
        g.lots[2].workers = 0;
        assert!(g.subject(2).is_none());
        assert_eq!(occupation(Lot::blueprint(FARM)), Builder);
    }
}
