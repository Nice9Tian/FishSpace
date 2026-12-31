//! Vulkan, no window or swapchain required. A screen owns its final texture;
//! projectors can sample it directly. Only the exporter requests a CPU copy.

mod camera;
mod gpu;
mod silk;
mod visitor;
use silk::Silk;
use visitor::Visitor;

use crate::sim::{POPULATION, World};
use anyhow::{Result, ensure};
use camera::Frame;
use gpu::*;
use wgpu::{
    BindingResource::{Sampler as S, TextureView as Tex},
    *,
};

pub use camera::{Room, View};
const COMMON: &str = include_str!("../../shaders/common.wgsl");
const CAUSTIC: &str = include_str!("../../shaders/caustic.wgsl");
const REEF: &str = include_str!("../../shaders/reef.wgsl");
const HALL: &str = include_str!("../../shaders/hall.wgsl");
const WATER: &str = include_str!("../../shaders/water.wgsl");
const BLOOM: &str = include_str!("../../shaders/bloom.wgsl");
const LENS: &str = include_str!("../../shaders/lens.wgsl");
const DEVELOP: &str = include_str!("../../shaders/develop.wgsl");
const MOTES: &str = include_str!("../../shaders/motes.wgsl");

pub struct Renderer {
    pub device: Device,
    pub queue: Queue,
    pub room: Room,
    frame: Buffer,
    atlas: TextureView,
    reflected: TextureView,
    lattice: Buffer,
    caustic: Program,
    water: Program,
    reef: Program,
    coast: Buffer,
    coast_indices: u32,
    hall: RenderPipeline,
    motes: Program,
    silk: Silk,
    visitor: Visitor,
    reduce: RenderPipeline,
    develop: RenderPipeline,
    lens: RenderPipeline,
}

struct Mockup {
    disk: Screen,
    band: Screen,
    mapping: BindGroup,
}

struct Plate {
    color: TextureView,
    depth: TextureView,
    resolve: BindGroup,
}

pub struct Screen {
    plate: Option<Plate>,
    mockup: Option<Box<Mockup>>,
    view: View,
    scene: TextureView,
    depth: TextureView,
    bloom: Vec<(TextureView, BindGroup)>,
    develop: BindGroup,
    pub output: TextureView,
}

impl Renderer {
    pub fn new() -> Result<Self> {
        let (device, queue) = open()?;
        let d = &device;
        let frame = d.create_buffer(&BufferDescriptor {
            label: Some("frame"),
            size: size_of::<Frame>() as u64,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let reflected = texture(d, 768, 768, HDR);
        let atlas = texture(d, 1536, 1536, HDR);
        let mut indices = Vec::new();
        grid(&mut indices, 0, 512, 512);
        let lattice = buffer(d, &indices, BufferUsages::INDEX);
        let linear = d.create_sampler(&SamplerDescriptor {
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            address_mode_u: AddressMode::Repeat,
            address_mode_v: AddressMode::Repeat,
            ..Default::default()
        });
        let caustic = Shader {
            name: "refraction",
            code: CAUSTIC,
            blend: Some(ADD),
            ..Default::default()
        }
        .build(d, &[frame.as_entire_binding()]);
        let hall = Shader {
            name: "room",
            code: HALL,
            depth: Some(false),
            ..Default::default()
        }
        .pipeline(d);
        let reef = Shader {
            name: "garden",
            code: REEF,
            depth: Some(true),
            blend: Some(BlendState::ALPHA_BLENDING),
            ..Default::default()
        }
        .build(d, &[frame.as_entire_binding()]);
        indices.clear();
        grid(&mut indices, 0, 160, 48);
        for i in 0..512 {
            grid(&mut indices, 10000 + i * 18, 1, 8);
        }
        let coast = buffer(d, &indices, BufferUsages::INDEX);
        let coast_indices = indices.len() as u32;
        let water = Shader {
            name: "water",
            code: WATER,
            depth: Some(false),
            ..Default::default()
        }
        .build(
            d,
            &[
                frame.as_entire_binding(),
                Tex(&atlas),
                S(&linear),
                Tex(&reflected),
            ],
        );
        let motes = Shader {
            name: "plankton",
            code: MOTES,
            depth: Some(false),
            blend: Some(ADD),
            ..Default::default()
        }
        .build(d, &[frame.as_entire_binding()]);
        let visitor = Visitor::new(d, &frame);
        let silk = Silk::new(d, &frame);
        let reduce = Shader {
            name: "bloom",
            code: BLOOM,
            ..Default::default()
        }
        .pipeline(d);
        let lens = Shader {
            name: "background aperture",
            code: LENS,
            depth: Some(false),
            ..Default::default()
        }
        .pipeline(d);
        let develop = Shader {
            name: "develop",
            code: DEVELOP,
            format: DISPLAY,
            ..Default::default()
        }
        .pipeline(d);
        Ok(Self {
            device,
            queue,
            room: Room::default(),
            frame,
            atlas,
            reflected,
            lattice,
            caustic,
            water,
            reef,
            coast,
            coast_indices,
            hall,
            motes,
            silk,
            visitor,
            reduce,
            lens,
            develop,
        })
    }

    pub fn screen(&self, view: View, width: u32, height: u32, scale: u32) -> Result<Screen> {
        let d = &self.device;
        let limit = d.limits().max_texture_dimension_2d;
        ensure!(
            (1..=2).contains(&scale)
                && (64..=limit / scale).contains(&width)
                && (64..=limit / scale).contains(&height),
            "invalid image size or supersampling factor"
        );
        ensure!(
            view != View::Floor || width == height,
            "the disk master needs a square target"
        );
        let (w, h) = (width * scale, height * scale);
        let scene = texture(d, w, h, HDR);
        let depth = texture(d, w, h, DEPTH);
        let output = texture(d, width, height, DISPLAY);
        let sampler = d.create_sampler(&SamplerDescriptor {
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            address_mode_u: if view == View::Wall {
                AddressMode::Repeat
            } else {
                AddressMode::ClampToEdge
            },
            ..Default::default()
        });
        let mut bloom: Vec<(TextureView, BindGroup)> = Vec::new();
        for m in 1..=6 {
            let input = bloom.last().map_or(&scene, |b| &b.0);
            let bind = group(
                d,
                &self.reduce,
                &[self.frame.as_entire_binding(), Tex(input), S(&sampler)],
            );
            bloom.push((texture(d, w >> m, h >> m, HDR), bind));
        }
        let mut bindings = vec![self.frame.as_entire_binding(), Tex(&scene), S(&sampler)];
        bindings.extend(bloom.iter().map(|b| Tex(&b.0)));
        let develop = group(d, &self.develop, &bindings);
        let mockup = if view == View::Hall {
            let n = h.clamp(800, 2048);
            let disk = self.screen(View::Floor, n, n, 1)?;
            let band = self.screen(View::Wall, n * 4, n * 4 / 5, 1)?;
            let wrap = d.create_sampler(&SamplerDescriptor {
                address_mode_u: AddressMode::Repeat,
                mag_filter: FilterMode::Linear,
                min_filter: FilterMode::Linear,
                ..Default::default()
            });
            let mapping = group(
                d,
                &self.hall,
                &[
                    self.frame.as_entire_binding(),
                    Tex(&disk.output),
                    Tex(&band.output),
                    S(&wrap),
                ],
            );
            Some(Box::new(Mockup {
                disk,
                band,
                mapping,
            }))
        } else {
            None
        };
        let plate = (view == View::Portrait).then(|| {
            // The unfocussed plate only needs half resolution. The selected
            // subject will be skinned at full scale on top, before bloom.
            let color = texture(d, w / 2, h / 2, HDR);
            let depth = texture(d, w / 2, h / 2, DEPTH);
            let resolve = group(
                d,
                &self.lens,
                &[
                    self.frame.as_entire_binding(),
                    Tex(&color),
                    S(&sampler),
                    Tex(&depth),
                ],
            );
            Plate {
                color,
                depth,
                resolve,
            }
        });
        Ok(Screen {
            plate,
            mockup,
            view,
            scene,
            depth,
            bloom,
            develop,
            output,
        })
    }

    /// Submit one camera. To render a pair, pass the same World to two screens
    /// before advancing the sensor/simulation clock. No GPU wait or readback.
    pub fn draw(&mut self, world: &World, screen: &Screen, subject: usize) -> Result<()> {
        ensure!(subject < POPULATION, "invalid portrait subject");
        if let Some(pair) = &screen.mockup {
            self.draw(world, &pair.disk, subject)?;
            self.draw(world, &pair.band, subject)?;
        }
        let size = screen.scene.texture().size();
        let frame = Frame::new(
            world,
            self.room,
            screen.view,
            size.width,
            size.height,
            subject,
        );
        self.queue
            .write_buffer(&self.frame, 0, bytemuck::bytes_of(&frame));
        let mut enc = self.device.create_command_encoder(&Default::default());
        if screen.mockup.is_none() {
            let mut pass = begin(&mut enc, &self.atlas, None);
            self.caustic.bind(&mut pass);
            pass.set_index_buffer(self.lattice.slice(..), IndexFormat::Uint32);
            pass.draw_indexed(0..512 * 512 * 6, 0, 0..1);
            drop(pass);
            let mut pool = begin(&mut enc, &self.reflected, None);
            self.silk.illuminate(&mut pool, &self.queue, world);
        }
        let mut hero = None;
        {
            let (color, depth) = screen
                .plate
                .as_ref()
                .map_or((&screen.scene, &screen.depth), |plate| {
                    (&plate.color, &plate.depth)
                });
            let mut pass = begin(&mut enc, color, Some(depth));
            if let Some(pair) = &screen.mockup {
                pass.set_pipeline(&self.hall);
                pass.set_bind_group(0, &pair.mapping, &[]);
            } else {
                self.water.bind(&mut pass);
            }
            pass.draw(0..3, 0..1);
            if !matches!(screen.view, View::Stage | View::Hall | View::Floor) {
                self.reef.bind(&mut pass);
                pass.set_index_buffer(self.coast.slice(..), IndexFormat::Uint32);
                for i in 0..16 {
                    let end = if screen.view == View::Wall && i == 8 {
                        2
                    } else {
                        1
                    };
                    pass.draw_indexed(0..self.coast_indices, 0, 2 * i..2 * i + end);
                }
            }
            if matches!(screen.view, View::Stage | View::Hall)
                && let Some(pose) = world.response().pose
            {
                self.visitor.draw(&self.queue, &mut pass, pose, frame.eye.w);
            }
            if screen.mockup.is_none() {
                hero = self
                    .silk
                    .draw(&mut pass, &self.queue, world, &frame, subject);
                self.motes.bind(&mut pass);
                let vertices = if screen.view == View::Wall { 12 } else { 6 };
                pass.draw(0..vertices, 0..8500);
            }
        }
        if let Some(plate) = &screen.plate {
            let mut pass = begin(&mut enc, &screen.scene, Some(&screen.depth));
            pass.set_pipeline(&self.lens);
            pass.set_bind_group(0, &plate.resolve, &[]);
            pass.draw(0..3, 0..1);
            if let Some(index) = hero {
                self.silk.portrait(&mut pass, index);
            }
        }
        for (layer, bind) in &screen.bloom {
            let mut pass = begin(&mut enc, layer, None);
            pass.set_pipeline(&self.reduce);
            pass.set_bind_group(0, bind, &[]);
            pass.draw(0..3, 0..1);
        }
        {
            let mut pass = begin(&mut enc, &screen.output, None);
            pass.set_pipeline(&self.develop);
            pass.set_bind_group(0, &screen.develop, &[]);
            pass.draw(0..3, 0..1);
        }
        self.queue.submit([enc.finish()]);
        Ok(())
    }

    pub fn rgba(&self, screen: &Screen) -> Result<Vec<u8>> {
        let tex = screen.output.texture();
        let size = tex.size();
        let row = size.width * 4;
        let padded = row.next_multiple_of(COPY_BYTES_PER_ROW_ALIGNMENT);
        let stage = self.device.create_buffer(&BufferDescriptor {
            label: Some("capture"),
            size: padded as u64 * size.height as u64,
            usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut enc = self.device.create_command_encoder(&Default::default());
        enc.copy_texture_to_buffer(
            tex.as_image_copy(),
            TexelCopyBufferInfo {
                buffer: &stage,
                layout: TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded),
                    rows_per_image: None,
                },
            },
            size,
        );
        self.queue.submit([enc.finish()]);
        let (tx, rx) = std::sync::mpsc::channel();
        stage.slice(..).map_async(MapMode::Read, move |r| {
            let _ = tx.send(r);
        });
        self.device.poll(PollType::wait_indefinitely())?;
        rx.recv()??;
        let data = stage.slice(..).get_mapped_range();
        let mut rgba = Vec::with_capacity(row as usize * size.height as usize);
        for line in data.chunks_exact(padded as usize) {
            rgba.extend_from_slice(&line[..row as usize]);
        }
        drop(data);
        stage.unmap();
        Ok(rgba)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wgsl() {
        for shader in [
            REEF,
            HALL,
            CAUSTIC,
            WATER,
            MOTES,
            BLOOM,
            DEVELOP,
            LENS,
            silk::SILK,
            silk::WAKE,
            silk::BOUNCE,
            visitor::VISITOR,
        ] {
            let source = [COMMON, shader].concat();
            let module = naga::front::wgsl::parse_str(&source)
                .unwrap_or_else(|e| panic!("{}", e.emit_to_string(&source)));
            naga::valid::Validator::new(
                naga::valid::ValidationFlags::all(),
                naga::valid::Capabilities::empty(),
            )
            .validate(&module)
            .unwrap_or_else(|e| panic!("{}", e.emit_to_string(&source)));
        }
    }
}
