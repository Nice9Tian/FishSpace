use super::{DT, FISH_PER_FAMILY, PELAGIC, ease, response};
use glam::{Quat, Vec3, vec3};
use std::f32::consts::TAU;

pub const LINKS: usize = 16;

#[derive(Clone, Copy, Debug)]
pub struct Joint {
    pub p: Vec3,
    pub dorsal: Vec3,
    pub side: Vec3,
}

/// A point mass at the shoulder, and a chain of fixed-length, delayed tangents.
#[derive(Clone, Debug)]
pub struct Fish {
    pub position: Vec3,
    pub velocity: Vec3,
    pub heading: Vec3,
    pub length: f32,
    pub phase: f32,
    pub effort: f32,
    pub visibility: f32,
    pub seed: f32,
    pub family: usize,
    pub(super) order: f32,
    pub(super) lane: f32,
    pub(super) depth: f32,
    turn: Vec3,
    bank: f32,
    delayed: [Vec3; LINKS],
}

impl Fish {
    pub(super) fn new(i: usize, rand: &mut impl FnMut() -> f32) -> Self {
        let family = i / FISH_PER_FAMILY;
        let deep = family >= PELAGIC;
        let angle = family as f32 * 2.40 + 0.24 * (rand() - 0.5);
        let ray = vec3(angle.sin(), 0., -angle.cos());
        let depth = if deep {
            -0.69
        } else {
            [0.78, -0.65, 1.47, 0.25, 2.28, -0.32, 1.05, 1.93][family % 8]
        } + 0.61 * (rand() - 0.5);
        let position = ray * (6.9 + rand() * 2.0) + Vec3::Y * depth;
        let heading = (ray.cross(Vec3::Y) - 0.15 * ray).normalize();
        let length = match i % FISH_PER_FAMILY {
            0 => 0.59 + rand() * 0.132,
            1..=5 => 0.29 + rand() * 0.145,
            _ => 0.135 + rand() * 0.155,
        };
        Self {
            position,
            velocity: heading * 0.65,
            heading,
            length: if deep { length * 0.76 } else { length },
            phase: TAU * rand(),
            effort: 0.5,
            visibility: 0.,
            seed: rand(),
            family,
            order: if deep {
                0.31 + 0.16 * (family - PELAGIC) as f32
            } else {
                0.09 + 0.74 * (family as f32 / PELAGIC as f32)
            } + 0.08 * rand(),
            lane: rand(),
            depth,
            turn: Vec3::ZERO,
            bank: 0.,
            delayed: [heading; LINKS],
        }
    }

    pub(super) fn swim(&mut self, target: Vec3, speed: f32, time: f32, alarm: f32) {
        let p = self.position;
        // Turn by applying a damped torque, not by rotating a velocity vector in place.
        let facing = self.heading;
        let across = facing.cross(Vec3::Y).normalize_or(Vec3::X);
        let axis = facing.cross(target).normalize_or(Vec3::Y);
        let err = facing.angle_between(target);
        let mobility = (0.56 / self.length).sqrt().min(1.34);
        let limit = (2.45 + alarm * 4.1) * mobility;
        let demand = axis * (err * (3.9 + alarm * 5.)).min(limit);
        self.turn = self.turn.lerp(demand, response(0.135 - 0.071 * alarm));
        let next = Quat::from_scaled_axis(self.turn * DT) * facing;
        self.heading = next.with_y(next.y.clamp(-0.54, 0.54)).normalize_or(facing);
        let roll = (self.turn.y * 0.21).clamp(-0.59, 0.59);
        self.bank += response(0.26) * (roll - self.bank);

        let flow = vec3(
            (time * 0.4 + p.z).sin(),
            0.47 * (p.x + time * 1.1).cos(),
            (time * 0.31 + p.x).cos(),
        ) * 0.052;
        let water = self.velocity - flow;
        let axial = water.dot(facing);
        let lateral = water - facing * axial;
        let drive = speed * (0.68 + 0.32 * facing.dot(target).max(0.));
        let coast = ease(
            0.31,
            0.91,
            (time * (2.1 + self.seed) + self.seed * 32.).sin(),
        ) * (1. - alarm);
        let effort = (0.26 + 0.37 * drive + 0.36 * (drive - axial) + alarm * 0.51).clamp(0.15, 1.)
            * (1. - 0.73 * coast);
        self.effort += response(0.13) * (effort - self.effort);
        let hz = (0.36 + 1.44 * self.effort + 0.45 * alarm) * mobility;
        self.phase = (self.phase + TAU * DT * hz) % TAU;
        let kick = 1. - 0.215 * (self.phase * 2.).cos();
        let motor =
            (1.45 * drive * drive + 2.85 * (drive - axial)).max(0.) * (1. - 0.89 * coast) * kick;
        let drag = 1.45 * axial * axial.abs();
        let normal = lateral * (7.1 + 3.8 * lateral.length());
        let lift = across * self.phase.sin() * self.effort * 0.23;
        self.velocity += (self.heading * motor - facing * drag - normal + lift) * DT * mobility;
        self.velocity = self.velocity.clamp_length_max(3.34);
        self.position += self.velocity * DT;

        // Delay turning from shoulder to tail. Faster swimmers transmit the
        // curve faster. Limit local curvature during a startle reversal.
        let lag = (0.047 * self.length / (0.36 + self.velocity.length())).clamp(0.012, 0.062);
        let mut prev = self.heading;
        for link in &mut self.delayed {
            *link = link.lerp(prev, response(lag)).normalize_or(prev);
            *link = (prev + (*link - prev).clamp_length_max(0.143)).normalize_or(prev);
            prev = *link;
        }
    }

    /// Mid-body bearing before the oscillation. A more stable reference for
    /// a camera than either the tip of the tail or the steering impulse.
    pub fn bearing(&self) -> Vec3 {
        self.delayed[8]
    }

    /// Sample the inextensible chain at render time; s=0 at snout, 1 at tail.
    pub fn joints(&self) -> [Joint; LINKS + 1] {
        let mut joints = [Joint {
            p: Vec3::ZERO,
            dorsal: Vec3::Y,
            side: Vec3::X,
        }; LINKS + 1];
        let mut p = Vec3::ZERO;
        let mut last = self.heading;
        for (i, j) in joints.iter_mut().enumerate() {
            let s = i as f32 / LINKS as f32;
            let rest = self.delayed[i.min(LINKS - 1)];
            let amplitude = 0.026 + 1.16 * s.powi(2);
            let twist = amplitude * (0.24 + 0.91 * self.effort) * (self.phase - 6.4 * s).sin();
            let fin = (0.028 + 0.13 * s) * (self.phase - 5.3 * s).sin();
            let forward = Quat::from_rotation_y(twist) * rest;
            let lateral = forward.cross(Vec3::Y).normalize_or(Vec3::X);
            let side = Quat::from_axis_angle(forward, self.bank + fin) * lateral;
            if i > 0 {
                p -= (forward + last).normalize_or(forward) * (self.length / LINKS as f32);
            }
            *j = Joint {
                p,
                side,
                dorsal: side.cross(forward),
            };
            last = forward;
        }
        let offset = self.position - joints[4].p;
        for j in &mut joints {
            j.p += offset;
        }
        joints
    }
}
