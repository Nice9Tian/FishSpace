//! Original parametric fish. Only a unit grid is stored for each patch;
//! silk.wgsl cuts the silhouette, attaches it to the spine and dyes it.
use super::{camera::Frame, gpu::*};
use crate::sim::{Fish, LINKS, POPULATION, World, ease, wake::HISTORY};
use bytemuck::{Pod, Zeroable};
use glam::{Vec3, Vec4, vec4};
use wgpu::*;

pub(super) const BOUNCE: &str = include_str!("../../shaders/bounce.wgsl");
pub(super) const WAKE: &str = include_str!("../../shaders/wake.wgsl");
const COLORS: [Vec4; 4] = [
    vec4(0.08, 0.84, 0.93, 0.),
    vec4(0.61, 0.19, 0.92, 0.),
    vec4(1., 0.39, 0.13, 0.),
    vec4(0.21, 0.49, 1., 0.),
];

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Wake {
    tint: Vec4,
    knots: [Vec4; HISTORY],
}

pub(super) const SILK: &str = include_str!("../../shaders/silk.wgsl");

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Rig {
    dye: Vec4,
    shape: Vec4,
    spine: [[Vec4; 3]; LINKS + 1],
}

fn pigment(f: &Fish) -> usize {
    if f.length > 0.57 {
        [2, 0, 1, 3][f.family % 4]
    } else if f.seed < 0.72 {
        [0, 3, 0, 3, 1, 2, 0, 1][f.family % 8]
    } else {
        (f.seed * 19.) as usize % 4
    }
}
impl Rig {
    fn new(f: &Fish, alpha: f32) -> Self {
        Self {
            dye: vec4(pigment(f) as f32, f.seed, f.phase, alpha),
            shape: vec4(f.length, f.effort, 0., 0.),
            spine: f
                .joints()
                .map(|j| [j.p.extend(0.), j.side.extend(0.), j.dorsal.extend(0.)]),
        }
    }
}

struct Pattern {
    vertices: Buffer,
    indices: Buffer,
    count: u32,
}
impl Pattern {
    fn draw(&self, pass: &mut RenderPass, instances: std::ops::Range<u32>) {
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.set_index_buffer(self.indices.slice(..), IndexFormat::Uint32);
        pass.draw_indexed(0..self.count, 0, instances);
    }

    fn new(d: &Device, res: u32) -> Self {
        let mut vertices = Vec::new();
        let mut indices = Vec::new();
        let mut patch = |kind: f32, side: f32, n: u32, m: u32| {
            let (n, m) = (n * res, m * res);
            grid(&mut indices, vertices.len() as u32, n, m);
            for y in 0..=m {
                for x in 0..=n {
                    vertices.push([x as f32 / n as f32, y as f32 / m as f32, kind, side]);
                }
            }
        };
        patch(0., 1., 32, 18); // body
        patch(1., 1., 14, 24); // caudal
        for side in [-1., 1.] {
            patch(2., side, 10, 13); // dorsal, anal
            patch(3., side, 10, 12); // pectorals
            patch(4., side, 18, 3); // ventral ribbons
        }
        Self {
            vertices: buffer(d, &vertices, BufferUsages::VERTEX),
            indices: buffer(d, &indices, BufferUsages::INDEX),
            count: indices.len() as u32,
        }
    }
}

pub(super) struct Silk {
    storage: Buffer,
    program: Program,
    bounce: Program,
    lights: Buffer,
    wakes: Buffer,
    dust: Program,
    school: Pattern,
    macro_lens: Pattern,
}

impl Silk {
    pub fn new(d: &Device, frame: &Buffer) -> Self {
        let storage = d.create_buffer(&BufferDescriptor {
            label: Some("spines"),
            size: (size_of::<Rig>() * POPULATION * 2) as u64,
            usage: BufferUsages::STORAGE | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let program = Shader {
            name: "silk",
            code: SILK,
            depth: Some(true),
            blend: Some(BlendState::ALPHA_BLENDING),
            attributes: &vertex_attr_array![0=> Float32x4],
            ..Default::default()
        }
        .build(d, &[frame.as_entire_binding(), storage.as_entire_binding()]);
        let wakes = d.create_buffer(&BufferDescriptor {
            label: Some("luminescence"),
            size: (size_of::<Wake>() * (POPULATION + 1)) as u64,
            usage: BufferUsages::STORAGE | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let dust = Shader {
            name: "luminescence",
            code: WAKE,
            depth: Some(false),
            blend: Some(ADD),
            ..Default::default()
        }
        .build(d, &[frame.as_entire_binding(), wakes.as_entire_binding()]);
        let bounce = Shader {
            name: "reflected light",
            code: BOUNCE,
            blend: Some(ADD),
            attributes: &vertex_attr_array![0=>Float32x4,1=>Float32x4,2=>Float32x4],
            step_mode: VertexStepMode::Instance,
            ..Default::default()
        }
        .build(d, &[frame.as_entire_binding()]);
        let lights = d.create_buffer(&BufferDescriptor {
            label: Some("light footprints"),
            size: (size_of::<[Vec4; 3]>() * POPULATION) as u64,
            usage: BufferUsages::VERTEX | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self {
            bounce,
            lights,
            dust,
            wakes,
            storage,
            program,
            school: Pattern::new(d, 1),
            macro_lens: Pattern::new(d, 4),
        }
    }

    pub fn illuminate(&self, pass: &mut RenderPass, q: &Queue, w: &World) {
        let mut sources = Vec::with_capacity(POPULATION);
        for f in w.fish().iter().filter(|f| f.visibility > 0.001) {
            let mut color = COLORS[pigment(f)];
            color.w = f.effort;
            sources.push([
                f.position.extend(f.length),
                f.heading.extend(f.visibility),
                color,
            ]);
        }
        if !sources.is_empty() {
            q.write_buffer(&self.lights, 0, bytemuck::cast_slice(&sources));
            self.bounce.bind(pass);
            pass.set_vertex_buffer(0, self.lights.slice(..));
            pass.draw(0..6, 0..sources.len() as u32);
        }
    }

    pub fn draw(
        &self,
        pass: &mut RenderPass,
        q: &Queue,
        w: &World,
        frame: &Frame,
        subject: usize,
    ) -> Option<u32> {
        let eye = frame.eye.truncate();
        let portrait = frame.lens.w > 0.;
        let mut order = w
            .fish()
            .iter()
            .enumerate()
            .filter(|(_, f)| f.visibility > 0.001)
            .collect::<Vec<_>>();
        order.sort_unstable_by(|a, b| {
            b.1.position
                .distance_squared(eye)
                .total_cmp(&a.1.position.distance_squared(eye))
        });
        let mut wakes = vec![Wake {
            tint: vec4(1., 0.57, 0.19, 1.),
            knots: w.wakes[0].0,
        }];
        let mut rigs = Vec::new();
        let mut hero = None;
        for (i, fish) in order {
            let d = fish.position - eye;
            let dist = d.length();
            let fade = if portrait && i == subject {
                1.
            } else if portrait {
                0.59 * ease(frame.lens.z * 1.18, frame.lens.z * 2.23, dist)
            } else if frame.room.w == 3. {
                // Dim foreground passers crossing the gesturing arm in the
                // explanatory film only. Never applied to the projection feeds.
                let clear = |point: Vec3| {
                    let ray = point - eye;
                    let sight = ray.normalize_or_zero();
                    let across = d.reject_from_normalized(sight).length();
                    let behind = d.dot(sight) - ray.length();
                    ease(-0.36, 0.11, behind).max(ease(0.16, 0.42, across))
                };
                let witness = w.response().pose.map_or(1., |pose| {
                    let head = clear(pose.pelvis + Vec3::Y * 0.64);
                    let arm = clear(frame.hand.truncate());
                    0.135 + 0.865 * head.min(arm)
                });
                ease(2.4, 4.1, dist) * ease(-0.01, 0.35, fish.position.y) * witness
            } else {
                // Start the dissolve before a long tail can slice the lens.
                ease(0.31 + 0.51 * fish.length, 0.91 + 0.46 * fish.length, dist)
            };
            if fade < 0.001 {
                continue;
            }
            let alpha = fish.visibility * fade;
            let rig = Rig::new(fish, alpha);
            if fish.length > 0.395 {
                let mut tint = COLORS[rig.dye.x as usize] * fade;
                tint.w = fish.seed;
                wakes.push(Wake {
                    tint,
                    knots: w.wakes[i + 1].0,
                });
            }
            if portrait && i == subject {
                hero = Some(rig);
                continue;
            }
            rigs.push(rig);
            if frame.room.w == 2. && d.z > 0. && d.x.abs() < fish.length {
                let mut other = rig;
                other.shape.z = 1.;
                rigs.push(other);
            }
        }
        if rigs.is_empty() && hero.is_none() {
            return None;
        }
        let count = rigs.len() as u32;
        rigs.extend(hero);
        q.write_buffer(&self.storage, 0, bytemuck::cast_slice(&rigs));
        self.program.bind(pass);
        self.school.draw(pass, 0..count);
        q.write_buffer(&self.wakes, 0, bytemuck::cast_slice(&wakes));
        self.dust.bind(pass);
        let copies = if frame.room.w == 2. { 2 } else { 1 };
        pass.draw(0..6 * copies, 0..640 + (wakes.len() as u32 - 1) * 88);

        hero.map(|_| count)
    }

    pub fn portrait(&self, pass: &mut RenderPass, index: u32) {
        self.program.bind(pass);
        self.macro_lens.draw(pass, index..index + 1);
    }
}
