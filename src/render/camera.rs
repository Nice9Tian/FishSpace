use crate::sim::World;
use bytemuck::{Pod, Zeroable};
use glam::{Vec3, Vec4, vec3};

/// Physical screen dimensions, in metres. The nodal eye is on the cylinder axis.
#[derive(Clone, Copy, Debug)]
pub struct Room {
    pub radius: f32,
    pub height: f32,
    pub eye_height: f32,
}

impl Default for Room {
    fn default() -> Self {
        Self {
            radius: 3.2,
            height: 4.,
            eye_height: 1.55,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum View {
    /// Eye point shared by the two projector masters.
    Eye,
    /// Floor master; square, looking down with -Z at the top.
    Floor,
    /// 360 degree wall master. Looking at -Z in the middle; seam behind the viewer.
    Wall,
    /// Shoulder camera tracking a single swimmer.
    Portrait,
    /// Third person witness of the live joint input (not a projector output).
    Stage,
    /// Off-axis installation mockup using both actual master textures.
    Hall,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(super) struct Frame {
    pub eye: Vec4,
    pub front: Vec4,
    pub right: Vec4,
    pub up: Vec4,
    pub room: Vec4,
    pub lens: Vec4,
    pub person: Vec4,
    pub hand: Vec4,
    pub feet: [Vec4; 2],
    pub steps: [Vec4; 4],
}

impl Frame {
    pub fn new(w: &World, room: Room, view: View, width: u32, height: u32, subject: usize) -> Self {
        let s = w.response();
        let t = w.time() as f32;
        let mut eye = Vec3::Y * room.eye_height;
        let mut front = vec3(0., -0.015, -1.).normalize();
        let mut right = Vec3::X;
        let mut tan = 0.68;
        let mut focus = 0.;
        let mut aperture = 0.;
        let mut mode = 0.;
        match view {
            View::Eye => {}
            View::Wall => {
                mode = 2.;
                front = Vec3::NEG_Z;
            }
            View::Floor => {
                mode = 1.;
                front = Vec3::NEG_Y;
                tan = room.radius / room.eye_height;
            }
            View::Portrait => {
                let fish = &w.fish()[subject];
                let axis = fish.bearing();
                let lateral = axis.cross(Vec3::Y).normalize_or(Vec3::X);
                let aim = fish.position - axis * fish.length * 0.199;
                let arc = 0.26 + 0.33 * (t * 0.63).sin();
                let elevation = 0.30 + 0.29 * (t * 0.49).cos();
                eye = aim + fish.length * (lateral * 1.39 + Vec3::Y * elevation + axis * arc);
                front = (aim - eye).normalize();
                right = front.cross(Vec3::Y).normalize();
                tan = 0.343;
                focus = eye.distance(aim);
                aperture = 0.012;
            }
            View::Hall => {
                mode = 4.;
                eye = vec3(0., room.eye_height + 0.38, room.radius * 0.91);
                front = vec3(0., -0.089, -1.).normalize();
                tan = 0.714;
            }
            View::Stage => {
                mode = 3.;
                eye = vec3(1.19, 4.68, 6.17);
                front = (vec3(-0.09, 0.97, -0.19) - eye).normalize();
                right = front.cross(Vec3::Y).normalize();
                tan = 0.375;
            }
        }
        let pose = s.pose.unwrap_or_default();
        Self {
            eye: eye.extend(t),
            front: front.extend(tan),
            right: right.extend(width as f32 / height as f32),
            up: right.cross(front).extend(s.daylight),
            room: Vec4::new(room.radius, room.height, room.eye_height, mode),
            lens: Vec4::new(width as f32, height as f32, focus, aperture),
            person: pose.pelvis.extend(s.orbit),
            hand: pose.hands[s.hand].extend(s.guiding),
            feet: pose
                .feet
                .map(|p| p.extend(if s.pose.is_some() { 1. } else { 0. })),
            steps: w.steps.ripples,
        }
    }
}
