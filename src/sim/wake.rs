//! Tiny world-space histories. We shed light where a tail (or fingertip)
//! actually was, not backwards along its *current* heading. Sampling on the
//! physics clock keeps this independent of film cadence and camera cuts.
use super::{Fish, Response, ease};
use glam::Vec4;

pub const HISTORY: usize = 32;
pub const STRIDE: u64 = 4;

#[derive(Default, Clone)]
pub(crate) struct Wake(pub [Vec4; HISTORY]);

impl Wake {
    fn add(&mut self, p: Vec4) {
        self.0.rotate_right(1);
        self.0[0] = p;
    }
    pub fn hand(&mut self, s: &Response) {
        if let Some(c) = s.release {
            let p = c.position() + 0.134 * c.direction;
            self.add(p.extend(1. - ease(0.15, 1.92, c.age)));
        } else if let Some(p) = s.pose {
            let q = p.hands[s.hand] + 0.134 * p.fingers[s.hand];
            self.add(q.extend(s.guiding));
        } else {
            self.add(Vec4::ZERO);
        }
    }
    pub fn tail(&mut self, f: &Fish) {
        if f.length > 0.395 && f.visibility > 0.001 {
            let p = f.joints()[13].p;
            self.add(p.extend(f.visibility * (0.31 + 0.69 * f.effort)));
        } else {
            self.add(Vec4::ZERO);
        }
    }
}

/// Four independent disturbances remain behind the person, rather than
/// translating a single circular texture along with the hip. xz, age, energy.
#[derive(Default)]
pub(crate) struct Steps {
    pub ripples: [Vec4; 4],
    raised: [bool; 2],
}

impl Steps {
    pub fn update(&mut self, s: &Response) {
        for r in &mut self.ripples {
            r.z = (r.z + super::DT).min(4.);
        }
        let Some(p) = s.pose else {
            self.raised = [false; 2];
            return;
        };
        for (foot, raised) in p.feet.iter().zip(&mut self.raised) {
            if foot.y > 0.12 {
                *raised = true;
            }
            if *raised && foot.y < 0.072 {
                *raised = false;
                self.ripples.rotate_right(1);
                self.ripples[0] = Vec4::new(foot.x, foot.z, 0., 0.29 + 0.71 * s.walking);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{Performance, PoseSource};
    use glam::Vec3;

    #[test]
    fn breaking_a_step_leaves_a_stationary_wave() {
        let mut track = Steps::default();
        let mut p = Performance.sample(0.).unwrap();
        let mut input = Response::default();
        for (x, y) in [(0., 0.05), (0.3, 0.15), (0.5, 0.06), (0.51, 0.08)] {
            p.feet[0] = Vec3::new(x, y, 0.);
            input.pose = Some(p);
            track.update(&input);
        }
        assert_eq!(track.ripples[0].x, 0.5);
        assert_eq!(track.ripples[0].z, crate::sim::DT);
        assert_eq!(track.ripples[1], Vec4::ZERO.with_z(4. * crate::sim::DT));
    }
}
