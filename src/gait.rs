// Transient animation state. Pose never drives simulation or the saved camera.
use super::{dist, Pos};
use std::f32::consts::{PI, TAU};

#[derive(Default, Debug)]
pub struct Gait {
    pub phase: f32,
    pub pace: f32,
    pub run: f32,
    pub yaw: f32,
    pub swimming: f32,
    pub air: f32,
    pub landing: f32,
    pub reach: f32,
    pub scan: f32,
    pub reading: bool,
    pub tablet: f32,
    pub drift: f32,
    pub orbit: Option<f32>,
    previous: Option<Pos>,
    last_height: f32,
}
fn blend(a: f32, b: f32, k: f32, dt: f32) -> f32 {
    a + (b - a) * (1. - (-k * dt).exp())
}
pub fn delta(a: f32, b: f32) -> f32 {
    (b - a + PI).rem_euclid(TAU) - PI
}
impl Gait {
    pub fn advance(&mut self, dt: f32, at: Pos, heading: f32, wet: bool, height: f32) {
        let old = self.previous.replace(at);
        if old.is_none() || dist(at, old.unwrap_or(at)) > 2. {
            self.yaw = heading;
            self.pace = 0.;
            self.run = 0.;
            self.swimming = wet as i32 as f32;
            self.air = 0.;
            self.landing = 0.;
            self.last_height = height;
        }
        if dt <= 0. {
            return;
        }
        self.tablet =
            (self.tablet + if self.reading { dt / 0.62 } else { -dt / 0.42 }).clamp(0., 1.);
        let from = old.unwrap_or(at);
        let d = dist(from, at);
        let d = if d > 2. { 0. } else { d };
        let speed = (d / dt).min(8.);
        let walking = (speed / 1.55).min(1.);
        let sprint = ((speed - 3.9) / 2.7).clamp(0., 1.);
        let target = if speed > 0.05 {
            (at[0] - from[0]).atan2(at[1] - from[1])
        } else {
            heading
        };
        let turn = delta(self.yaw, target);
        self.yaw = (self.yaw + turn * (1. - (-18. * dt).exp())).rem_euclid(TAU);
        self.drift = blend(self.drift, turn.clamp(-0.8, 0.8), 8., dt);
        self.pace = blend(self.pace, walking, 19., dt);
        self.run = blend(self.run, sprint, 11., dt);
        self.swimming = blend(self.swimming, wet as i32 as f32, 10., dt);
        self.landing = (self.landing - dt * 3.8).max(0.);
        if self.last_height > 0. && height <= 0. && !wet {
            self.landing = 1.;
        }
        self.last_height = height;
        self.air = blend(
            self.air,
            (height * 3.).min(1.),
            if height > 0. { 20. } else { 30. },
            dt,
        );
        // Full left-right cycles per metre. Pushing a rock cannot advance a foot.
        if height == 0. {
            let period = if wet {
                2.1
            } else {
                (1.05 + 0.26 * speed).min(3.05)
            };
            self.phase = (self.phase + d / period * TAU).rem_euclid(TAU);
        }
        self.reach = (self.reach - dt / 0.91).max(0.);
        self.scan = (self.scan - dt / 1.45).max(0.);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stride_follows_displacement_and_freeze() {
        let mut result = 0.;
        for hz in [30, 60, 120] {
            let mut m = Gait::default();
            let dt = 1. / hz as f32;
            for i in 0..=hz {
                m.advance(dt, [0., 3.8 * dt * i as f32], 0., false, 0.);
            }
            if hz > 30 {
                assert!(delta(result, m.phase).abs() < 0.0001)
            }
            result = m.phase;
            for _ in 0..hz {
                m.advance(dt, [0., 3.8], 0., false, 0.);
            }
            assert!(delta(result, m.phase).abs() < 0.0001 && m.pace < 0.001);
            m.reach = 1.;
            m.advance(0., [0., 3.8], 0., false, 0.);
            assert_eq!(m.reach, 1.);
        }
    }
    #[test]
    fn reading_reverses_without_a_jump_at_any_frame_rate() {
        for hz in [30, 60, 120] {
            let mut m = Gait {
                reading: true,
                ..Gait::default()
            };
            let dt = 1. / hz as f32;
            for _ in 0..(hz * 3 / 10) {
                m.advance(dt, [0.; 2], 0., false, 0.);
            }
            assert!((m.tablet - 0.30 / 0.62).abs() < 0.0001);
            let partial = m.tablet;
            m.reading = false;
            m.advance(0., [0.; 2], 0., false, 0.);
            assert_eq!(partial, m.tablet);
            m.advance(dt, [0.; 2], 0., false, 0.);
            assert!((m.tablet - partial + dt / 0.42).abs() < 0.0001);
            for _ in 0..hz {
                m.advance(dt, [0.; 2], 0., false, 0.);
            }
            assert_eq!(m.tablet, 0.);
        }
    }
    #[test]
    fn transitions_and_wrap() {
        let mut m = Gait::default();
        m.advance(0.1, [0.; 2], TAU - 0.01, false, 0.);
        m.advance(0.1, [0.; 2], 0.01, false, 1.);
        assert!(delta(m.yaw, 0.).abs() < 0.02 && m.air > 0.8);
        m.advance(0.1, [0.; 2], 0.01, false, 0.);
        assert_eq!(m.landing, 1.);
        for _ in 0..8 {
            m.advance(0.1, [0.; 2], 0., true, 0.);
        }
        assert!(m.swimming > 0.99 && m.landing == 0.);
    }
}
