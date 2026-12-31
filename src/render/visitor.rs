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
        let turn = (p.hands[1] + p.hands[0] - 2. * hip).x.clamp(-1., 1.);
        let lift = (p.hands[1].y - hip.y + 0.136).clamp(0., 1.);
        let lean = vec3(
            sway * 0.6 + 0.041 * turn,
            0.,
            0.007 * (time * 1.62).sin() - 0.056 * lift,
        );
        let neck = hip + vec3(0., 0.51, 0.) + lean;
        let gaze = vec3(0.078 * turn, -0.013 * lift, -0.021 * lift);
        self.oval(neck, Vec3::Y * 0.122, 0.051, 1., 0.);
        self.oval(
            neck + gaze + vec3(0., 0.152, -0.018),
            Vec3::Y * 0.136,
            0.094,
            1.13,
            0.,
        );
        self.oval(
            neck + gaze * 0.69 + vec3(0., 0.183, 0.004),
            Vec3::Y * 0.141,
            0.105,
            1.06,
            3.,
        );
        self.oval(
            neck + gaze * 0.12 + vec3(0., 0.288, 0.071),
            Vec3::Y * 0.064,
            0.067,
            0.96,
            3.,
        );
        // Narrow ribbon following the movement of the head.
        for k in [-1., 1.] {
            let mut ribbon = Vec::new();
            for u in 0..=12 {
                let t = u as f32 / 12.;
                let flutter = (time * 1.86 - 4.8 * t + 1.18 * k).sin();
                let p = neck
                    + gaze * 0.29
                    + vec3(
                        (0.04 + 0.055 * t) * k + 0.032 * flutter * t,
                        0.255 - (0.206 + k * 0.028) * t,
                        0.104 + 0.025 * flutter * t,
                    );
                ribbon.push((p, 0.009 - 0.005 * t, 0.003));
            }
            self.loft(&ribbon, 4., Vec3::X);
        }
        let mut dress = Vec::new();
        for (h, x, z) in [
            (0.528_f32, 0.077, 0.078),
            (0.502, 0.121, 0.094),
            (0.476, 0.209, 0.098),
            (0.434, 0.196, 0.107),
            (0.345, 0.172, 0.121),
            (0.251, 0.146, 0.102),
            (0.192, 0.14, 0.098),
            (0.138, 0.145, 0.102),
            (0.047, 0.173, 0.119),
            (-0.05, 0.186, 0.131),
            (-0.211, 0.203, 0.151),
            (-0.32, 0.235, 0.164),
            (-0.451, 0.277, 0.225),
            (-0.564, 0.34, 0.268),
        ] {
            let lift = -h.min(0.);
            dress.push((
                hip + lean * (h * 2.).clamp(0., 1.)
                    + vec3(
                        lift * (2.56 * sway + 0.066 * (time * 1.75).sin()),
                        h,
                        0.087 * lift,
                    ),
                x,
                z + lift * sway.abs(),
            ));
        }
        self.loft(&dress, 1., Vec3::X);
        for (i, j) in [-1., 1.].into_iter().enumerate() {
            let a = hip + lean + vec3(j * 0.183, 0.452, 0.024 * turn * j);
            let b = p.elbows[i];
            let c = p.hands[i];
            let dir = (c - b).normalize_or(Vec3::NEG_Y);
            let finger = p.fingers[i].normalize_or(dir);
            let shoulder = a.lerp(b, 0.06);
            self.oval(shoulder, Vec3::Y * 0.066, 0.065, 1., 1.7);
            let sag = Vec3::Y * -0.016;
            self.loft(
                &[
                    (a, 0.062, 0.063),
                    (a.lerp(b, 0.19), 0.064, 0.059),
                    (a.lerp(b, 0.46), 0.054, 0.053),
                    (a.lerp(b, 0.76), 0.049, 0.046),
                    (a.lerp(b, 0.9), 0.053, 0.05),
                    (b, 0.054, 0.054),
                    (b.lerp(c, 0.15), 0.06, 0.054),
                    (b.lerp(c, 0.35) + sag * 0.57, 0.068, 0.059),
                    (b.lerp(c, 0.61) + sag, 0.082, 0.071),
                    (b.lerp(c, 0.65) + sag, 0.087, 0.073),
                    (b.lerp(c, 0.625), 0.033, 0.033),
                ],
                1.5,
                Vec3::Z,
            );
            let across = (Vec3::Z + j * 0.31 * Vec3::X)
                .reject_from_normalized(finger)
                .normalize_or(Vec3::X);
            let palm = across.cross(finger).normalize_or(Vec3::Y);
            self.loft(
                &[
                    (b.lerp(c, 0.48), 0.043, 0.041),
                    (b.lerp(c, 0.8), 0.033, 0.029),
                    (c, 0.026, 0.02),
                    (c + finger * 0.035, 0.033, 0.018),
                    (c + finger * 0.065, 0.037, 0.017),
                    (c + finger * 0.085, 0.03, 0.012),
                    (c + finger * 0.096, 0.012, 0.004),
                ],
                0.,
                across,
            );
            for (n, length) in [0.057, 0.079, 0.085, 0.076, 0.059].into_iter().enumerate() {
                let slope = (n as f32 - 2.5) * 0.017;
                let root = c + across * slope + finger * if n > 0 { 0.077 } else { 0.037 };
                let tip = root + finger * length + across * slope * 0.59;
                let mid = root.lerp(tip, 0.5) + palm * (0.005 * j);
                let start = if n == 0 { root + across * 0.021 } else { root };
                self.loft(
                    &[
                        (start, 0.011, 0.012),
                        (mid, 0.008, 0.008),
                        (tip, 0.005, 0.005),
                        (tip + finger * 0.003, 0., 0.),
                    ],
                    0.,
                    across,
                );
            }
            let foot = p.feet[i];
            let thigh = hip + Vec3::X * j * 0.092;
            let knee = thigh.lerp(foot, 0.5) - Vec3::Z * (0.043 + foot.y * 0.63);
            self.loft(
                &[
                    (thigh, 0.089, 0.089),
                    (knee, 0.062, 0.063),
                    (knee.lerp(foot, 0.36), 0.054, 0.061),
                    (knee.lerp(foot, 0.82), 0.038, 0.039),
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
