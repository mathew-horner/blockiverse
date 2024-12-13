use std::time::Duration;

use wgpu::util::DeviceExt;
use winit::event::*;
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::Window;

use crate::camera::{self, Camera, CameraController, CameraUniform};
use crate::player::Player;
use crate::vertex_buffer::{Vertex, VertexBuffer};
use crate::world::World;

const CUBE_FACES: &[CubeFace] = &[
    // Front Face
    CubeFace {
        vertices: [
            [0.5, -0.5, 0.5],
            [-0.5, -0.5, 0.5],
            [-0.5, 0.5, 0.5],
            [0.5, -0.5, 0.5],
            [-0.5, 0.5, 0.5],
            [0.5, 0.5, 0.5],
        ],
        normal: [0.0, 0.0, -1.0],
    },
    // Back Face
    CubeFace {
        vertices: [
            [0.5, -0.5, -0.5],
            [0.5, 0.5, -0.5],
            [-0.5, 0.5, -0.5],
            [0.5, -0.5, -0.5],
            [-0.5, 0.5, -0.5],
            [-0.5, -0.5, -0.5],
        ],
        normal: [0.0, 0.0, 1.0],
    },
    // Left Face
    CubeFace {
        vertices: [
            [-0.5, 0.5, -0.5],
            [-0.5, 0.5, 0.5],
            [-0.5, -0.5, 0.5],
            [-0.5, 0.5, -0.5],
            [-0.5, -0.5, 0.5],
            [-0.5, -0.5, -0.5],
        ],
        normal: [-1.0, 0.0, 0.0],
    },
    // Right Face
    CubeFace {
        vertices: [
            [0.5, -0.5, -0.5],
            [0.5, -0.5, 0.5],
            [0.5, 0.5, 0.5],
            [0.5, -0.5, -0.5],
            [0.5, 0.5, 0.5],
            [0.5, 0.5, -0.5],
        ],
        normal: [1.0, 0.0, 0.0],
    },
    // Top Face
    CubeFace {
        vertices: [
            [-0.5, 0.5, -0.5],
            [0.5, 0.5, -0.5],
            [0.5, 0.5, 0.5],
            [-0.5, 0.5, -0.5],
            [0.5, 0.5, 0.5],
            [-0.5, 0.5, 0.5],
        ],
        normal: [0.0, 1.0, 0.0],
    },
    // Bottom Face
    CubeFace {
        vertices: [
            [0.5, -0.5, -0.5],
            [-0.5, -0.5, -0.5],
            [-0.5, -0.5, 0.5],
            [0.5, -0.5, -0.5],
            [-0.5, -0.5, 0.5],
            [0.5, -0.5, 0.5],
        ],
        normal: [0.0, -1.0, 0.0],
    },
];

struct CubeFace {
    vertices: [[f32; 3]; 6],
    normal: [f32; 3],
}

pub struct Engine<'a> {
    pub size: winit::dpi::PhysicalSize<u32>,

    surface: wgpu::Surface<'a>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    shader: wgpu::ShaderModule,
    render_pipeline_layout: wgpu::PipelineLayout,
    render_pipeline: wgpu::RenderPipeline,
    vertex_buffer_layout: wgpu::VertexBufferLayout<'static>,
    vertex_buffers: Vec<VertexBuffer>,
    camera: Camera,
    camera_projection: camera::Projection,
    pub camera_controller: CameraController,
    camera_uniform: CameraUniform,
    camera_buffer: wgpu::Buffer,
    camera_bind_group: wgpu::BindGroup,
    polygon_mode: wgpu::PolygonMode,
    depth_texture: wgpu::Texture,
    pub mouse_pressed: bool,
    player: Player,

    // The window must be declared after the surface so
    // it gets dropped after it as the surface contains
    // unsafe references to the window's resources.
    window: &'a Window,
}

impl<'a> Engine<'a> {
    pub async fn new(window: &'a Window) -> Self {
        let size = window.inner_size();

        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::PRIMARY,
            ..Default::default()
        });

        let surface = instance.create_surface(window).unwrap();

        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::default(),
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
            })
            .await
            .unwrap();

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

        let camera = camera::Camera::new((0.0, 5.0, 10.0), cgmath::Deg(-90.0), cgmath::Deg(-20.0));
        let camera_projection =
            camera::Projection::new(config.width, config.height, cgmath::Deg(45.0), 0.1, 100.0);
        let camera_controller = camera::CameraController::new(4.0, 0.4);

        let mut camera_uniform = CameraUniform::new();
        camera_uniform.update_view_proj(&camera, &camera_projection);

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

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
        });

        let vertex_buffer_layout = Vertex::vertex_buffer_layout();

        let depth_texture = create_depth_texture(&device, &config);
        // let depth_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
        //     address_mode_u: wgpu::AddressMode::ClampToEdge,
        //     address_mode_v: wgpu::AddressMode::ClampToEdge,
        //     address_mode_w: wgpu::AddressMode::ClampToEdge,
        //     mag_filter: wgpu::FilterMode::Linear,
        //     min_filter: wgpu::FilterMode::Linear,
        //     mipmap_filter: wgpu::FilterMode::Nearest,
        //     compare: Some(wgpu::CompareFunction::LessEqual),
        //     lod_min_clamp: 0.0,
        //     lod_max_clamp: 100.0,
        //     ..Default::default()
        // });

        let render_pipeline_layout =
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("Render Pipeline Layout"),
                bind_group_layouts: &[&camera_bind_group_layout],
                push_constant_ranges: &[],
            });

        let polygon_mode = wgpu::PolygonMode::Fill;
        let render_pipeline = create_render_pipeline(
            &device,
            &render_pipeline_layout,
            &shader,
            &vertex_buffer_layout,
            config.format.clone(),
            polygon_mode,
        );

        Self {
            size,
            surface,
            device,
            queue,
            config,
            shader,
            render_pipeline_layout,
            render_pipeline,
            vertex_buffer_layout,
            vertex_buffers: Vec::new(),
            camera,
            camera_projection,
            camera_controller,
            camera_buffer,
            camera_bind_group,
            camera_uniform,
            depth_texture,
            polygon_mode,
            mouse_pressed: false,
            player: Player::default(),
            window,
        }
    }

    pub fn window(&self) -> &Window {
        &self.window
    }

    pub fn resize(&mut self, new_size: winit::dpi::PhysicalSize<u32>) {
        if new_size.width > 0 && new_size.height > 0 {
            self.size = new_size;
            self.config.width = new_size.width;
            self.config.height = new_size.height;
            self.surface.configure(&self.device, &self.config);
            self.depth_texture = create_depth_texture(&self.device, &self.config);
            self.camera_projection.resize(new_size.width, new_size.height);
        }
    }

    pub fn input(&mut self, event: &WindowEvent) -> bool {
        match event {
            WindowEvent::KeyboardInput {
                event: KeyEvent { physical_key: PhysicalKey::Code(key), state, .. },
                ..
            } => match key {
                KeyCode::KeyF => {
                    if *state == ElementState::Pressed {
                        self.next_polygon_mode();
                        true
                    } else {
                        false
                    }
                },
                other => {
                    self.camera_controller.process_keyboard(*other, *state)
                        || self.player.process_keyboard(*other, *state)
                },
            },
            WindowEvent::MouseWheel { delta, .. } => {
                self.camera_controller.process_scroll(delta);
                true
            },
            WindowEvent::MouseInput { button: MouseButton::Left, state, .. } => {
                self.mouse_pressed = *state == ElementState::Pressed;
                true
            },
            _ => false,
        }
    }

    fn next_polygon_mode(&mut self) {
        self.polygon_mode = match self.polygon_mode {
            wgpu::PolygonMode::Fill => wgpu::PolygonMode::Line,
            wgpu::PolygonMode::Line => wgpu::PolygonMode::Fill,
            _ => unreachable!("point mode should not be used"),
        };
        self.render_pipeline = create_render_pipeline(
            &self.device,
            &self.render_pipeline_layout,
            &self.shader,
            &self.vertex_buffer_layout,
            self.config.format.clone(),
            self.polygon_mode,
        );
    }

    pub fn update(&mut self, dt: Duration) {
        self.player.update();
        self.camera_controller.update_camera(&mut self.camera, dt);
        self.camera_uniform.update_view_proj(&self.camera, &self.camera_projection);
        self.queue.write_buffer(
            &self.camera_buffer,
            0,
            bytemuck::cast_slice(&[self.camera_uniform]),
        );
    }

    pub fn render(&mut self) -> Result<(), wgpu::SurfaceError> {
        let output = self.surface.get_current_texture()?;
        let color_attachment_view =
            output.texture.create_view(&wgpu::TextureViewDescriptor::default());
        let depth_stencil_attachment_view =
            self.depth_texture.create_view(&wgpu::TextureViewDescriptor::default());

        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("Render Encoder"),
        });

        {
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Render Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &color_attachment_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color { r: 0.0, g: 0.0, b: 0.0, a: 1.0 }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &depth_stencil_attachment_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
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

pub fn load_world(engine: &mut Engine, world: &World) {
    const VERTEX_BUFFER_CAPACITY: usize = 65536 * 4;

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
                                for cube_face in CUBE_FACES {
                                    for [x, y, z] in cube_face.vertices {
                                        vertices.push(Vertex {
                                            position: [
                                                (chunk_x_offset * crate::world::CHUNK_SIZE) as f32
                                                    + x_offset as f32
                                                    + x,
                                                (chunk_y_offset * crate::world::CHUNK_SIZE) as f32
                                                    + y_offset as f32
                                                    + y,
                                                (chunk_z_offset * crate::world::CHUNK_SIZE) as f32
                                                    + z_offset as f32
                                                    + z,
                                            ],
                                            color: block.shader_color(),
                                            normal: cube_face.normal,
                                        })
                                    }
                                }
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

fn create_render_pipeline(
    device: &wgpu::Device,
    layout: &wgpu::PipelineLayout,
    shader: &wgpu::ShaderModule,
    vertex_buffer_layout: &wgpu::VertexBufferLayout,
    texture_format: wgpu::TextureFormat,
    polygon_mode: wgpu::PolygonMode,
) -> wgpu::RenderPipeline {
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("Render Pipeline"),
        layout: Some(layout),
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: "vs_main",
            buffers: std::slice::from_ref(vertex_buffer_layout),
            compilation_options: Default::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: "fs_main",
            targets: &[Some(wgpu::ColorTargetState {
                format: texture_format,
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
            polygon_mode,
            unclipped_depth: false,
            conservative: false,
        },
        depth_stencil: Some(wgpu::DepthStencilState {
            format: wgpu::TextureFormat::Depth32Float,
            depth_write_enabled: true,
            depth_compare: wgpu::CompareFunction::Less,
            stencil: wgpu::StencilState::default(),
            bias: wgpu::DepthBiasState::default(),
        }),
        multisample: wgpu::MultisampleState {
            count: 1,
            mask: !0,
            alpha_to_coverage_enabled: false,
        },
        multiview: None,
        cache: None,
    })
}

fn create_depth_texture(
    device: &wgpu::Device,
    config: &wgpu::SurfaceConfiguration,
) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some("Depth Texture"),
        size: wgpu::Extent3d {
            width: config.width.max(1),
            height: config.height.max(1),
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth32Float,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    })
}
