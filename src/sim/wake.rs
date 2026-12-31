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
