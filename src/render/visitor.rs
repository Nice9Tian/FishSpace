//! A clothed, anonymous witness made only of swept rings. Exists in review
//! views, never in either of the projection masters. Follows the sensor pose.
use super::gpu::*;
use crate::sim::Pose;
use glam::{Vec3, Vec4, vec3};
use std::f32::consts::TAU;
use wgpu::*;

pub(super) const VISITOR: &str = include_str!("../../shaders/visitor.wgsl");
const N: u32 = 48;

#[derive(Default)]
struct Tailor {
    vertices: Vec<[Vec4; 2]>,
    indices: Vec<u32>,
}

impl Tailor {
    /// Ring centre, elliptical half-axes and material. The first axis is
    /// chosen consistently along the sweep, including at the elbow and knee.
    fn loft(&mut self, section: &[(Vec3, f32, f32)], cloth: f32, axis: Vec3) {
        let start = self.vertices.len() as u32;
        let mut tangent = axis;
        for (i, &(p, w, d)) in section.iter().enumerate() {
            let lo = section[i.saturating_sub(1)].0;
            let hi = section[(i + 1).min(section.len() - 1)].0;
            let along = (hi - lo).normalize_or(Vec3::Y);
            tangent = tangent
                .reject_from_normalized(along)
                .normalize_or(along.any_orthonormal_vector());
            let other = tangent.cross(along);
            let top = i as f32 / (section.len() - 1) as f32;
            for k in 0..=N {
                let a = TAU * k as f32 / N as f32;
                let normal = tangent * a.cos() + other * a.sin();
                let pleat = if cloth == 1. {
                    1. + (0.066 * (a * 12.).sin() + 0.022 * (a * 19.).sin()) * top.powi(2)
                } else {
                    1.
                };
                let pos = p + (tangent * (w * a.cos()) + other * (d * a.sin())) * pleat;
                self.vertices.push([pos.extend(cloth), normal.extend(top)]);
            }
        }
        grid(&mut self.indices, start, N, section.len() as u32 - 1);
    }

    fn oval(&mut self, base: Vec3, axis: Vec3, radius: f32, ratio: f32, material: f32) {
        let mut rings = Vec::new();
        for i in 0..=16 {
            let a = TAU * 0.5 * i as f32 / 16.;
            rings.push((
                base + axis * a.cos(),
                radius * a.sin(),
                radius * ratio * a.sin(),
            ));
        }
        self.loft(&rings, material, Vec3::X);
    }

    fn dress(&mut self, p: Pose, time: f32) {
        let hip = p.pelvis;
        let sway = (p.feet[0].z - p.feet[1].z) * 0.05;
        let neck = hip + vec3(0., 0.51, 0.);
        self.oval(neck, Vec3::Y * 0.122, 0.064, 1., 0.);
        self.oval(
            neck + vec3(0., 0.16, -0.023),
            Vec3::Y * 0.143,
            0.096,
            1.13,
            0.,
        );
        self.oval(
            neck + vec3(0., 0.192, 0.003),
            Vec3::Y * 0.127,
            0.109,
            1.06,
            3.,
        );
        self.oval(
            neck + vec3(0., 0.264, 0.075),
            Vec3::Y * 0.059,
            0.065,
            0.96,
            3.,
        );
        let mut dress = Vec::new();
        for (h, x, z) in [
            (0.525_f32, 0.067, 0.078),
            (0.502, 0.121, 0.094),
            (0.469, 0.203, 0.098),
            (0.432, 0.207, 0.107),
            (0.345, 0.172, 0.121),
            (0.251, 0.146, 0.102),
            (0.192, 0.14, 0.098),
            (0.138, 0.145, 0.102),
            (0.047, 0.173, 0.119),
            (-0.05, 0.186, 0.131),
            (-0.211, 0.203, 0.151),
            (-0.32, 0.235, 0.164),
            (-0.451, 0.281, 0.201),
            (-0.534, 0.32, 0.214),
        ] {
            let lift = -h.min(0.);
            dress.push((
                hip + vec3(sway + lift * 0.069 * (time * 1.75).sin(), h, 0.023 * lift),
                x,
                z + lift * sway.abs(),
            ));
        }
        self.loft(&dress, 1., Vec3::X);
        for (i, j) in [-1., 1.].into_iter().enumerate() {
            let a = hip + vec3(j * 0.183, 0.449, 0.);
            let b = p.elbows[i];
            let c = p.hands[i];
            let dir = (c - b).normalize_or(Vec3::NEG_Y);
            let finger = p.fingers[i].normalize_or(dir);
            let shoulder = a.lerp(b, 0.1);
            self.oval(shoulder, Vec3::Y * 0.071, 0.074, 1., 1.7);
            self.loft(
                &[
                    (a, 0.073, 0.071),
                    (a.lerp(b, 0.29), 0.064, 0.064),
                    (a.lerp(b, 0.8), 0.061, 0.058),
                    (b, 0.059, 0.062),
                    (b.lerp(c, 0.26), 0.066, 0.063),
                    (b.lerp(c, 0.73), 0.071, 0.062),
                    (b.lerp(c, 0.74), 0.034, 0.034),
                ],
                1.5,
                Vec3::Z,
            );
            self.loft(
                &[
                    (b.lerp(c, 0.52), 0.042, 0.045),
                    (c, 0.029, 0.029),
                    (c + finger * 0.058, 0.036, 0.024),
                    (c + finger * 0.091, 0.035, 0.018),
                    (c + finger * 0.144, 0.022, 0.014),
                    (c + finger * 0.158, 0.001, 0.001),
                ],
                0.,
                Vec3::Z,
            );
            let foot = p.feet[i];
            let thigh = hip + Vec3::X * j * 0.092;
            let knee = thigh.lerp(foot, 0.5) - Vec3::Z * (0.043 + foot.y * 0.63);
            self.loft(
                &[
                    (thigh, 0.089, 0.089),
                    (knee, 0.081, 0.085),
                    (knee.lerp(foot, 0.36), 0.077, 0.071),
                    (knee.lerp(foot, 0.82), 0.048, 0.049),
                    (foot, 0.037, 0.035),
                ],
                2.,
                Vec3::X,
            );
            self.oval(foot - Vec3::Z * 0.065, Vec3::Y * 0.044, 0.056, 2.44, 2.);
        }
    }
}

pub(super) struct Visitor {
    program: Program,
    vertices: Buffer,
    indices: Buffer,
}

impl Visitor {
    pub fn new(d: &Device, frame: &Buffer) -> Self {
        let program = Shader {
            name: "visitor",
            code: VISITOR,
            depth: Some(true),
            attributes: &vertex_attr_array![0=>Float32x4,1=>Float32x4],
            ..Default::default()
        }
        .build(d, &[frame.as_entire_binding()]);
        let dynamic = |usage| {
            d.create_buffer(&BufferDescriptor {
                label: Some("visitor"),
                size: 512 * 1024,
                usage: BufferUsages::COPY_DST | usage,
                mapped_at_creation: false,
            })
        };
        Self {
            program,
            vertices: dynamic(BufferUsages::VERTEX),
            indices: dynamic(BufferUsages::INDEX),
        }
    }

    pub fn draw(&self, q: &Queue, pass: &mut RenderPass, pose: Pose, time: f32) {
        let mut v = Tailor::default();
        v.dress(pose, time);
        q.write_buffer(&self.vertices, 0, bytemuck::cast_slice(&v.vertices));
        q.write_buffer(&self.indices, 0, bytemuck::cast_slice(&v.indices));
        self.program.bind(pass);
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.set_index_buffer(self.indices.slice(..), IndexFormat::Uint32);
        pass.draw_indexed(0..v.indices.len() as u32, 0, 0..1);
    }
}
