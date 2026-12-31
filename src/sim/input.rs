//! The sensor boundary. Metres; +Y up, visitor initially looking down -Z.
//! Joint pairs are always [left, right]. No gesture labels enter the simulation.

use super::{DT, ease, response};
use glam::{Vec3, vec3};

#[derive(Clone, Copy, Debug, Default)]
pub struct Pose {
    pub pelvis: Vec3,
    pub elbows: [Vec3; 2],
    pub hands: [Vec3; 2],
    pub feet: [Vec3; 2],
    /// Unit pointing vectors, or zero when not available.
    pub fingers: [Vec3; 2],
}

impl Pose {
    pub(super) fn valid(&self) -> bool {
        std::iter::once(&self.pelvis)
            .chain(&self.elbows)
            .chain(&self.hands)
            .chain(&self.feet)
            .chain(&self.fingers)
            .all(|v| v.is_finite() && v.length_squared() < 100.)
    }

    fn smooth(&mut self, next: Self, k: f32) {
        self.pelvis = self.pelvis.lerp(next.pelvis, k);
        for i in 0..2 {
            self.hands[i] = self.hands[i].lerp(next.hands[i], k);
            self.elbows[i] = self.elbows[i].lerp(next.elbows[i], k);
            self.feet[i] = self.feet[i].lerp(next.feet[i], k);
            self.fingers[i] = self.fingers[i].lerp(next.fingers[i], k);
        }
    }
}

/// Return an interpolated pose at simulation time, or None for tracking loss.
pub trait PoseSource {
    fn sample(&mut self, seconds: f64) -> Option<Pose>;
}

/// The demonstration is just another sensor. All easing here acts on joints,
/// never on fish, lighting, or the interaction state machine.
pub struct Performance;

impl Performance {
    pub const SECONDS: u32 = 54;
}

impl PoseSource for Performance {
    fn sample(&mut self, seconds: f64) -> Option<Pose> {
        let t = seconds as f32;
        let walk = ease(29., 35.5, t);
        let stride = walk * std::f32::consts::PI * 7.;
        let gait = ease(29., 30., t) * (1. - ease(34.5, 35.5, t));
        let path = |u: f32| vec3(0.16, 0., 0.35).lerp(vec3(-1.05, 0., -0.86), u);
        let centre = path(walk);
        let lift = 0.009 * (1.53 * t).sin() + 0.016 * gait * (2. * stride).cos();
        let mut pose = Pose {
            pelvis: centre + vec3(-0.033 * gait * stride.sin(), 0.94 + lift, 0.),
            ..Pose::default()
        };
        let open = ease(35.8, 38.8, t) * (1. - ease(44., 44.55, t));
        for (i, side) in [-1., 1.].into_iter().enumerate() {
            // Alternating stance and swing: each planted foot stays in place.
            let mut planted = 0.;
            let mut high = 0.;
            for k in (i..7).step_by(2) {
                let phase = ease(k as f32, k as f32 + 1., walk * 7.);
                let step = (k + 2).min(7) as f32 / 7.;
                planted += (step - planted) * phase;
                high += (phase * std::f32::consts::PI).sin().max(0.);
            }
            pose.feet[i] = path(planted)
                + vec3(
                    side * (0.09 + gait * 0.008),
                    0.044 + high * 0.103,
                    -0.073 * side * gait,
                );
            let step = side * gait * stride.cos();
            let shoulder = pose.pelvis + vec3(0.185 * side, 0.48, 0.);
            let rest = vec3(0.291 * side, -0.136, -0.088 + step * 0.197);
            let mut wrist = rest.lerp(
                vec3(0.782 * side, 0.31 + 0.078 * (1.43 * t + side).sin(), -0.207),
                open,
            );
            if i == 1 {
                // Reach across the body, then trace a wide arc out to the right.
                let sweep = ease(19.9, 24.55, t);
                let reach = ease(17., 19.9, t) * (1. - ease(26.15, 28.65, t));
                let arc = (sweep * std::f32::consts::PI).sin();
                wrist = wrist.lerp(
                    vec3(
                        -0.23 + 1.067 * sweep,
                        0.36 + 0.17 * arc + 0.11 * sweep,
                        -0.422 - 0.213 * arc + 0.25 * sweep,
                    ),
                    reach,
                );
                wrist +=
                    vec3(-0.756, 0.49, -0.38) * (ease(43.91, 44.16, t) - ease(44.16, 44.75, t));
            }
            let hand = pose.pelvis + wrist;
            let axis = (hand - shoulder).normalize_or(Vec3::NEG_Y);
            let bend = vec3(side * 0.36, -1., 0.55)
                .reject_from_normalized(axis)
                .normalize_or(Vec3::Z);
            let depth = (0.335_f32.powi(2) - 0.25 * hand.distance_squared(shoulder))
                .max(0.)
                .sqrt();
            pose.elbows[i] = shoulder.lerp(hand, 0.5) + bend * depth;
            pose.hands[i] = hand;
            pose.fingers[i] = (hand - pose.elbows[i]).normalize_or_zero();
        }
        Some(pose)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Current {
    pub origin: Vec3,
    pub direction: Vec3,
    pub age: f32,
}

impl Current {
    pub fn position(self) -> Vec3 {
        self.origin + self.direction * (4.6 * (1. - (-self.age * 0.48).exp()))
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Response {
    pub pose: Option<Pose>,
    pub daylight: f32,
    pub stillness: f32,
    pub drift: Vec3,
    pub guiding: f32,
    pub hand: usize,
    pub velocity: Vec3,
    pub release: Option<Current>,
    pub orbit: f32,
    pub walking: f32,
    /// Age of the last abrupt action; infinity before the first one.
    pub startled: f32,
}

impl Default for Response {
    fn default() -> Self {
        Self {
            pose: None,
            daylight: 1.,
            stillness: 0.,
            drift: Vec3::ZERO,
            guiding: 0.,
            hand: 1,
            velocity: Vec3::ZERO,
            release: None,
            orbit: 0.,
            walking: 0.,
            startled: f32::INFINITY,
        }
    }
}

#[derive(Default)]
pub(super) struct Listener {
    pub state: Response,
    missing: f32,
    velocity: Pose,
    thrown: bool,
    open: bool,
    moving: bool,
    bright_from: Option<f32>,
    recovery: f32,
    sweep: Vec3,
}

impl Listener {
    pub fn tick(&mut self, sample: Option<Pose>) {
        let s = &mut self.state;
        s.startled += DT;
        if let Some(c) = &mut s.release {
            c.age += DT;
            if c.age > 5.5 {
                s.release = None;
            }
        }
        let Some(next) = sample.filter(Pose::valid) else {
            self.missing += DT;
            if self.missing > 0.3 {
                s.pose = None;
                s.walking = 0.;
                s.guiding = 0.;
                s.orbit = 0.;
                s.release = None;
                s.stillness = (s.stillness - DT / 6.).max(0.);
                s.daylight += response(2.) * (1. - s.daylight);
                self.bright_from = None;
                s.drift = Vec3::ZERO;
                s.velocity = Vec3::ZERO;
                self.open = false;
                self.moving = false;
                self.thrown = false;
            }
            return;
        };
        // Reacquiring a skeleton must not be interpreted as a high speed limb.
        if s.pose.is_none() || self.missing > 0.08 {
            s.pose = Some(next);
            self.velocity = Pose::default();
            self.sweep = Vec3::ZERO;
        }
        self.missing = 0.;
        let p = s.pose.as_mut().unwrap();
        let old = *p;
        p.smooth(next, response(0.058));
        let mut v = Pose {
            pelvis: (p.pelvis - old.pelvis) / DT,
            ..Pose::default()
        };
        for i in 0..2 {
            v.hands[i] = (p.hands[i] - old.hands[i]) / DT;
            v.elbows[i] = (p.elbows[i] - old.elbows[i]) / DT;
            v.feet[i] = (p.feet[i] - old.feet[i]) / DT;
        }
        self.velocity.smooth(v, response(0.055));
        let v = &self.velocity;
        let peak = |a: [Vec3; 2]| a[0].length().max(a[1].length());
        let feet = peak(v.feet);
        let arms = peak(v.hands).max(peak(v.elbows));
        let body = v.pelvis.length();
        let fast = body > 1.12 || arms > 1.68 || feet > 2.28;
        if fast {
            s.startled = 0.;
            s.stillness = 0.;
            s.release = None;
            s.guiding = 0.;
            s.orbit = 0.;
            s.walking = 0.;
            self.thrown = false;
            self.moving = false;
            self.open = false;
            self.sweep = Vec3::ZERO;
            if self.bright_from.is_none() {
                self.bright_from = Some(s.daylight);
                self.recovery = 0.;
            }
        }
        // The flee impulse and the lighting envelope run on independent clocks.
        if let Some(low) = self.bright_from {
            self.recovery += DT;
            s.daylight = low + (1. - low) * ease(1.15, 7.1, self.recovery);
            if self.recovery >= 7.1 {
                self.bright_from = None;
            }
        } else if s.startled > 8.5 {
            let rest = 1. - ease(0.065, 0.16, arms.max(feet).max(body));
            s.stillness = (s.stillness + DT * rest / 16.0).min(1.);
            // A dropout can desynchronise stillness and the light. Rejoin
            // the dimming curve with a slew limit instead of a one-frame cut.
            let error = 1. - ease(0.09, 1., s.stillness) - s.daylight;
            s.daylight += (response(0.15) * error).clamp(-0.2 * DT, 0.2 * DT);
        }
        if s.startled < 3. {
            return;
        }
        let span = p.hands[0].distance(p.hands[1]);
        self.open = span > if self.open { 1.12 } else { 1.42 }
            && p.hands.iter().all(|h| h.y > p.pelvis.y + 0.18);
        let gait = body.max(0.45 * feet);
        self.moving = gait > if self.moving { 0.068 } else { 0.156 };
        s.walking += response(0.34) * (self.moving as u8 as f32 - s.walking);
        s.drift = s.drift.lerp(v.pelvis, response(0.48));
        s.orbit += response(0.52) * (self.open as u8 as f32 - s.orbit);
        let speed = |i: usize| {
            (v.hands[i] - v.pelvis)
                .length()
                .max((v.elbows[i] - v.pelvis).length() * 0.8)
        };
        if speed(1 - s.hand) > speed(s.hand) + 0.12 && s.guiding < 0.25 {
            s.hand = 1 - s.hand;
            self.sweep = Vec3::ZERO;
            s.velocity = Vec3::ZERO;
            self.thrown = false;
        }
        let i = s.hand;
        let arm = p.hands[i] - p.pelvis;
        let lift = ease(-0.07, 0.18, arm.y);
        let rel = v.hands[i] - v.pelvis;
        if lift < 0.12 {
            self.thrown = false;
            self.sweep = Vec3::ZERO;
        }
        // Two hands opening together should not elect a leader on the way up.
        let opening = span > 0.79
            && (0..2).all(|j| {
                let outward = (p.hands[j] - p.pelvis).with_y(0.).normalize_or_zero();
                (v.hands[j] - v.pelvis).dot(outward) > 0.04
            });
        let can_lead = s.release.is_none()
            && !opening
            && !self.open
            && !self.moving
            && !self.thrown
            && s.orbit < 0.18;
        let follow = if can_lead {
            lift * ease(0.026, 0.12, speed(i))
        } else {
            0.
        };
        let tau = if follow > s.guiding {
            0.34
        } else if !can_lead {
            0.2
        } else {
            1.45
        };
        s.guiding += response(tau) * (follow - s.guiding);
        s.velocity = s.velocity.lerp(rel, response(0.21));
        self.sweep = self.sweep.lerp(rel, response(0.58));
        let extent = arm.with_y(0.).length();
        if can_lead
            && s.guiding > 0.57
            && extent > 0.768
            && self.sweep.dot(arm) > 0.07
            && speed(i) < self.sweep.length() * 0.91
        {
            let point = p.fingers[i].normalize_or_zero();
            let dir = self.sweep.normalize_or_zero() + point * 0.92;
            s.release = Some(Current {
                origin: p.hands[i],
                direction: dir.with_y(dir.y * 0.43).normalize_or(Vec3::NEG_Z),
                age: 0.,
            });
            s.guiding = 0.;
            self.thrown = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::HZ;

    #[test]
    fn abrupt_legs_or_rising_cancel_a_slow_lead() {
        for limb in 0..3 {
            let mut l = Listener::default();
            for t in 0..22 * HZ {
                l.tick(Performance.sample(t as f64 / HZ as f64));
            }
            assert!(l.state.guiding > 0.9);
            let mut p = l.state.pose.unwrap();
            match limb {
                0 => p.pelvis.y += 0.5,
                1 => p.feet[0].z += 0.6,
                _ => p.elbows[0].x -= 0.56,
            }
            for _ in 0..12 {
                l.tick(Some(p));
            }
            assert!(l.state.startled < 0.1 && l.state.daylight < 0.01);
            assert_eq!(l.state.guiding, 0.);
            assert!(l.state.release.is_none());
        }
    }

    #[test]
    fn release_is_inferred_on_either_side_and_only_once() {
        for mirror in [true, false] {
            let mut l = Listener::default();
            let mut launches = 0;
            for t in 0..44 * HZ {
                let mut p = Performance.sample(t as f64 / HZ as f64).unwrap();
                if mirror {
                    p.pelvis.x *= -1.;
                    for pair in [&mut p.feet, &mut p.hands, &mut p.elbows, &mut p.fingers] {
                        pair.swap(0, 1);
                        for v in pair {
                            v.x *= -1.;
                        }
                    }
                }
                l.tick(Some(p));
                if let Some(c) = l.state.release {
                    if c.age == 0. {
                        launches += 1;
                    }
                    assert_eq!(l.state.hand, usize::from(!mirror));
                    assert_eq!(c.direction.x < 0., mirror);
                }
            }
            assert_eq!(launches, 1);
        }
    }

    #[test]
    fn reacquire_without_light_jump_or_phantom_motion() {
        let mut l = Listener::default();
        for t in 0..16 * HZ {
            l.tick(Performance.sample(t as f64 / HZ as f64));
        }
        for _ in 0..HZ {
            l.tick(None);
        }
        assert!(l.state.pose.is_none() && l.state.daylight > 0.2);
        for _ in 0..HZ {
            let prev = l.state.daylight;
            l.tick(Performance.sample(38.));
            assert!((l.state.daylight - prev).abs() <= 0.002);
            assert!(l.state.startled.is_infinite());
        }
    }
}
