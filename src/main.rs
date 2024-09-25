mod camera;
mod vertex_buffer;

use wgpu::util::DeviceExt;
use winit::event::*;
use winit::event_loop::EventLoop;
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Window, WindowBuilder};

use crate::camera::{Camera, CameraController, CameraUniform};
use crate::vertex_buffer::{Vertex, VertexBuffer};

const CUBE_VERTEX_OFFSETS: &[[f32; 3]] = &[
    // Front Face
    [0.5, -0.5, 0.5],
    [-0.5, -0.5, 0.5],
    [-0.5, 0.5, 0.5],
    [0.5, -0.5, 0.5],
    [-0.5, 0.5, 0.5],
    [0.5, 0.5, 0.5],
    // Back Face
    [0.5, -0.5, -0.5],
    [0.5, 0.5, -0.5],
    [-0.5, 0.5, -0.5],
    [0.5, -0.5, -0.5],
    [-0.5, 0.5, -0.5],
    [-0.5, -0.5, -0.5],
    // Left Face
    [-0.5, 0.5, -0.5],
    [-0.5, 0.5, 0.5],
    [-0.5, -0.5, 0.5],
    [-0.5, 0.5, -0.5],
    [-0.5, -0.5, 0.5],
    [-0.5, -0.5, -0.5],
    // Right Face
    [0.5, -0.5, -0.5],
    [0.5, -0.5, 0.5],
    [0.5, 0.5, 0.5],
    [0.5, -0.5, -0.5],
    [0.5, 0.5, 0.5],
    [0.5, 0.5, -0.5],
    // Top Face
    [-0.5, 0.5, -0.5],
    [0.5, 0.5, -0.5],
    [0.5, 0.5, 0.5],
    [-0.5, 0.5, -0.5],
    [0.5, 0.5, 0.5],
    [-0.5, 0.5, 0.5],
    // Bottom Face
    [0.5, -0.5, -0.5],
    [-0.5, -0.5, -0.5],
    [-0.5, -0.5, 0.5],
    [0.5, -0.5, -0.5],
    [-0.5, -0.5, 0.5],
    [0.5, -0.5, 0.5],
];

struct Engine<'a> {
    surface: wgpu::Surface<'a>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    size: winit::dpi::PhysicalSize<u32>,
    render_pipeline: wgpu::RenderPipeline,
    vertex_buffers: Vec<VertexBuffer>,
    camera: Camera,
    camera_controller: CameraController,
    camera_uniform: CameraUniform,
    camera_buffer: wgpu::Buffer,
    camera_bind_group: wgpu::BindGroup,

    // The window must be declared after the surface so
    // it gets dropped after it as the surface contains
    // unsafe references to the window's resources.
    window: &'a Window,
}

impl<'a> Engine<'a> {
    async fn new(window: &'a Window) -> Self {
        let size = window.inner_size();

        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::PRIMARY,
            ..Default::default()
        });

        // Create the surface, which is what we will render to.
        let surface = instance.create_surface(window).unwrap();

        // Request an adapter, which is a handle to the GPU.
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::default(),
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
            })
            .await
            .unwrap();

        // Request a device, which is an open connection to the GPU.
        //
        // This connection is used to create resources such as vertex buffers, shaders,
        // pipelines, etc.
        //
        // This function also returns a handle to the command queue, which is used to
        // execute various mutative operations on the GPU.
        let (device, queue) = adapter
            .request_device(
                &wgpu::DeviceDescriptor {
                    label: None,
                    required_features: wgpu::Features::POLYGON_MODE_LINE,
                    required_limits: wgpu::Limits::default(),
                    memory_hints: Default::default(),
                },
                None,
            )
            .await
            .unwrap();

        // Configure the surface.

        let surface_caps = surface.get_capabilities(&adapter);
        let surface_format = surface_caps
            .formats
            .iter()
            .copied()
            .find(|f| f.is_srgb())
            .unwrap_or(surface_caps.formats[0]);

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: surface_format,
            width: size.width,
            height: size.height,
            present_mode: surface_caps.present_modes[0],
            alpha_mode: surface_caps.alpha_modes[0],
            desired_maximum_frame_latency: 2,
            view_formats: vec![],
        };

        // Set up the camera.

        let camera = Camera {
            eye: (0.0, 1.0, 2.0).into(),
            up: cgmath::Vector3::unit_y(),
            aspect: config.width as f32 / config.height as f32,
            fovy: 45.0,
            znear: 0.1,
            zfar: 100.0,
        };
        let camera_controller = CameraController::new(0.2);

        let mut camera_uniform = CameraUniform::new();
        camera_uniform.update(&camera);

        let camera_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Camera Buffer"),
            contents: bytemuck::cast_slice(&[camera_uniform]),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let camera_bind_group_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
                label: Some("camera_bind_group_layout"),
            });

        let camera_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            layout: &camera_bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: camera_buffer.as_entire_binding(),
            }],
            label: Some("camera_bind_group"),
        });

        // Create our all-in-one shader module.
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
        });

        // Create the render pipeline.

        let vertex_buffer_layout = Vertex::buffer_layout();

        let render_pipeline_layout =
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("Render Pipeline Layout"),
                bind_group_layouts: &[&camera_bind_group_layout],
                push_constant_ranges: &[],
            });

        let render_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Render Pipeline"),
            layout: Some(&render_pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: "vs_main",
                buffers: &[vertex_buffer_layout],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: "fs_main",
                targets: &[Some(wgpu::ColorTargetState {
                    format: config.format,
                    blend: Some(wgpu::BlendState {
                        color: wgpu::BlendComponent::REPLACE,
                        alpha: wgpu::BlendComponent::REPLACE,
                    }),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Cw,
                cull_mode: Some(wgpu::Face::Back),
                polygon_mode: wgpu::PolygonMode::Line,
                unclipped_depth: false,
                conservative: false,
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState {
                count: 1,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            multiview: None,
            cache: None,
        });

        Self {
            surface,
            device,
            queue,
            config,
            size,
            render_pipeline,
            vertex_buffers: Vec::new(),
            camera,
            camera_controller,
            camera_buffer,
            camera_bind_group,
            camera_uniform,
            window,
        }
    }

    fn window(&self) -> &Window {
        &self.window
    }

    fn resize(&mut self, new_size: winit::dpi::PhysicalSize<u32>) {
        if new_size.width > 0 && new_size.height > 0 {
            self.size = new_size;
            self.config.width = new_size.width;
            self.config.height = new_size.height;
            self.surface.configure(&self.device, &self.config);
            self.camera.aspect = self.config.width as f32 / self.config.height as f32;
        }
    }

    fn input(&mut self, event: &WindowEvent) -> bool {
        self.camera_controller.process_event(event)
    }

    fn update(&mut self) {
        self.camera_controller.update(&mut self.camera);
        self.camera_uniform.update(&self.camera);
        self.queue.write_buffer(
            &self.camera_buffer,
            0,
            bytemuck::cast_slice(&[self.camera_uniform]),
        );
    }

    fn render(&mut self) -> Result<(), wgpu::SurfaceError> {
        let output = self.surface.get_current_texture()?;
        let view = output.texture.create_view(&wgpu::TextureViewDescriptor::default());

        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("Render Encoder"),
        });

        {
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Render Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color { r: 0.0, g: 0.0, b: 0.0, a: 1.0 }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                occlusion_query_set: None,
                timestamp_writes: None,
            });
            render_pass.set_pipeline(&self.render_pipeline);
            render_pass.set_bind_group(0, &self.camera_bind_group, &[]);

            for buffer in self.vertex_buffers.iter() {
                render_pass.set_vertex_buffer(0, buffer.buffer.slice(..));
                render_pass.draw(0..buffer.count, 0..1);
            }
        }

        self.queue.submit(std::iter::once(encoder.finish()));
        output.present();

        Ok(())
    }
}

const WORLD_CHUNK_LENGTH: usize = 10;
const WORLD_CHUNK_HEIGHT: usize = 5;
const WORLD_CHUNK_WIDTH: usize = 10;

struct World {
    chunks: Vec<Vec<Vec<Chunk>>>,
}

impl World {
    fn empty() -> Self {
        let mut id = 0;
        let chunks = (0..WORLD_CHUNK_LENGTH)
            .map(|_| {
                (0..WORLD_CHUNK_HEIGHT)
                    .map(|_| {
                        (0..WORLD_CHUNK_WIDTH)
                            .map(|_| {
                                id += 1;
                                Chunk::new(id)
                            })
                            .collect()
                    })
                    .collect()
            })
            .collect();

        Self { chunks }
    }
}

const CHUNK_SIZE: usize = 16;

struct Chunk {
    id: u32,
    data: [[[Option<Block>; CHUNK_SIZE]; CHUNK_SIZE]; CHUNK_SIZE],
}

impl Chunk {
    fn new(id: u32) -> Self {
        Self { id, data: Default::default() }
    }
}

enum Block {
    Grass = 1,
    Dirt,
}

impl Block {
    fn shader_color(&self) -> [f32; 3] {
        match self {
            Self::Grass => [0.0, 1.0, 0.0],
            Self::Dirt => [0.6, 0.2, 0.2],
        }
    }
}

fn load_world(engine: &mut Engine, world: &World) {
    const VERTEX_BUFFER_CAPACITY: usize = 65536;

    for (chunk_z_offset, a) in world.chunks.iter().enumerate() {
        for (chunk_y_offset, b) in a.iter().enumerate() {
            for (chunk_x_offset, chunk) in b.iter().enumerate() {
                let vertex_buffer = engine.device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("Vertex Buffer"),
                    size: (std::mem::size_of::<Vertex>() * VERTEX_BUFFER_CAPACITY) as u64,
                    usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });

                let mut vertices = Vec::new();

                for (z_offset, a) in chunk.data.iter().enumerate() {
                    for (y_offset, b) in a.iter().enumerate() {
                        for (x_offset, block) in b.iter().enumerate() {
                            if let Some(block) = block {
                                vertices.extend(CUBE_VERTEX_OFFSETS.into_iter().map(|[x, y, z]| {
                                    Vertex {
                                        position: [
                                            (chunk_x_offset * CHUNK_SIZE) as f32
                                                + x_offset as f32
                                                + *x,
                                            (chunk_y_offset * CHUNK_SIZE) as f32
                                                + y_offset as f32
                                                + *y,
                                            (chunk_z_offset * CHUNK_SIZE) as f32
                                                + z_offset as f32
                                                + *z,
                                        ],
                                        color: block.shader_color(),
                                    }
                                }))
                            }
                        }
                    }
                }

                engine.queue.write_buffer(&vertex_buffer, 0, bytemuck::cast_slice(&vertices));
                engine.queue.submit([]);

                engine.vertex_buffers.push(VertexBuffer {
                    buffer: vertex_buffer,
                    chunk_id: chunk.id,
                    count: vertices.len() as u32,
                });
            }
        }
    }
}

fn flat_world(world: &mut World) {
    for chunk in world.chunks.iter_mut().map(|a| a.get_mut(0).unwrap()).flat_map(|b| b.iter_mut()) {
        for x in 0..CHUNK_SIZE {
            for z in 0..CHUNK_SIZE {
                chunk.data[z][0][x] = Some(Block::Grass);
            }
        }
    }
}

#[tokio::main]
async fn main() {
    env_logger::init();
    let event_loop = EventLoop::new().unwrap();
    let window = WindowBuilder::new().with_title("my-craft").build(&event_loop).unwrap();

    let mut engine = Engine::new(&window).await;
    let mut world = World::empty();
    flat_world(&mut world);
    load_world(&mut engine, &world);

    let mut surface_configured = false;

    event_loop
        .run(move |event, control_flow| {
            match event {
                Event::WindowEvent { ref event, window_id }
                    if window_id == engine.window().id() =>
                {
                    if !engine.input(event) {
                        match event {
                            WindowEvent::CloseRequested
                            | WindowEvent::KeyboardInput {
                                event:
                                    KeyEvent {
                                        state: ElementState::Pressed,
                                        physical_key: PhysicalKey::Code(KeyCode::Escape),
                                        ..
                                    },
                                ..
                            } => control_flow.exit(),
                            WindowEvent::Resized(physical_size) => {
                                log::info!("physical_size: {physical_size:?}");
                                surface_configured = true;
                                engine.resize(*physical_size);
                            },
                            WindowEvent::RedrawRequested => {
                                // This tells winit that we want another frame after this one
                                engine.window().request_redraw();

                                if !surface_configured {
                                    return;
                                }

                                engine.update();
                                match engine.render() {
                                    Ok(_) => {},
                                    // Reconfigure the surface if it's lost or outdated
                                    Err(
                                        wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated,
                                    ) => engine.resize(engine.size),
                                    // The system is out of memory, we should probably quit
                                    Err(wgpu::SurfaceError::OutOfMemory) => {
                                        log::error!("OutOfMemory");
                                        control_flow.exit();
                                    },
                                    // This happens when the a frame takes too long to present
                                    Err(wgpu::SurfaceError::Timeout) => {
                                        log::warn!("Surface timeout")
                                    },
                                }
                            },
                            _ => {},
                        }
                    }
                },
                _ => {},
            }
        })
        .unwrap();
}
