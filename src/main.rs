#![allow(unused)]
use std::collections::HashSet;
use std::time::{Duration, Instant};

use camera::Camera;
use cgmath::Vector3;
use vertex_buffer::VertexBuffer;
use winit::event::*;
use winit::event_loop::EventLoop;
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::WindowBuilder;
use world::{
    ChunksAbout, CHUNK_SIZE, WORLD_CHUNK_X_COUNT, WORLD_CHUNK_Y_COUNT, WORLD_CHUNK_Z_COUNT,
};

use crate::player::Player;
use crate::voxel_gfx::VoxelGraphics;
use crate::world::{load_world, perlin_world, World};

mod camera;
mod cube;
mod player;
mod util;
mod vertex_buffer;
mod voxel_gfx;
mod world;

const VIEWABLE_CHUNKS: u32 = 9;

#[derive(Default)]
struct FpsTracker {
    frames: u32,
    average_delta_time: f64,
}

impl FpsTracker {
    const REPORT_AFTER_FRAME_COUNT: u32 = 50;

    fn tick(&mut self, delta_time: Duration) -> Option<f64> {
        let delta_secs = delta_time.as_secs_f64();
        self.average_delta_time = (self.average_delta_time * self.frames as f64 + delta_secs)
            / (self.frames as f64 + 1.0);
        self.frames += 1;

        if self.frames == Self::REPORT_AFTER_FRAME_COUNT {
            let fps = 1.0 / self.average_delta_time;
            self.frames = 0;
            self.average_delta_time = 0.0;
            Some(fps)
        } else {
            None
        }
    }
}

struct StartupBencher {
    checkpoints: Vec<(&'static str, Instant)>,
}

impl StartupBencher {
    fn new() -> Self {
        Self { checkpoints: vec![("", Instant::now())] }
    }

    fn checkpoint(&mut self, label: &'static str) {
        self.checkpoints.push((label, Instant::now()));
    }

    fn report(&self) {
        for idx in 1..self.checkpoints.len() {
            let delta_time = self.checkpoints[idx].1 - self.checkpoints[idx - 1].1;
            log::info!("{}: {delta_time:?}", self.checkpoints[idx].0);
        }
    }
}

#[tokio::main]
async fn main() {
    env_logger::init();

    let event_loop = EventLoop::new().unwrap();
    let window = WindowBuilder::new().with_title("blockiverse").build(&event_loop).unwrap();

    #[cfg(benchmarks)]
    let mut bencher = StartupBencher::new();

    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::PRIMARY,
        ..Default::default()
    });
    let surface = instance.create_surface(&window).unwrap();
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
    let mut window_size = window.inner_size();
    let mut surface_config = wgpu::SurfaceConfiguration {
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        format: surface_format,
        width: window_size.width,
        height: window_size.height,
        present_mode: surface_caps.present_modes[0],
        alpha_mode: surface_caps.alpha_modes[0],
        desired_maximum_frame_latency: 2,
        view_formats: vec![],
    };
    surface.configure(&device, &surface_config);

    #[cfg(benchmarks)]
    bencher.checkpoint("wgpu setup");

    let mut world = World::default();
    // TODO: This should be configurable, but just make a perlin world for now.
    perlin_world(&mut world);

    #[cfg(benchmarks)]
    bencher.checkpoint("world generation");

    let mut camera = Camera::new(&device, &surface_config);
    let mut chunks_about = world.chunks_about(camera.orientation.position, VIEWABLE_CHUNKS);
    let mut voxel_gfx =
        VoxelGraphics::init(&device, &queue, &surface_config, &camera.bind_group_layout);
    let mut player = Player::default();
    let mut mouse_pressed = false;
    let mut fps_tracker = FpsTracker::default();

    #[cfg(benchmarks)]
    bencher.checkpoint("game state initialization");

    let vertex_buffers = load_world(&world, &device, &queue);

    #[cfg(benchmarks)]
    bencher.checkpoint("load world");

    let output = surface.get_current_texture().unwrap();
    render(output, &voxel_gfx, &camera, &vertex_buffers, &chunks_about);

    #[cfg(benchmarks)]
    {
        bencher.checkpoint("draw first frame");
        bencher.report();
    }

    let mut surface_configured = false;
    let mut last_render_at = Instant::now();

    let world_bounds = Vector3::new(
        (WORLD_CHUNK_X_COUNT * CHUNK_SIZE) as f32 - 0.1,
        (WORLD_CHUNK_Y_COUNT * CHUNK_SIZE) as f32 - 0.1,
        (WORLD_CHUNK_Z_COUNT * CHUNK_SIZE) as f32 - 0.1,
    );

    event_loop
        .run(|event, control_flow| match event {
            Event::DeviceEvent { event: DeviceEvent::MouseMotion { delta: (dx, dy) }, .. } => {
                if mouse_pressed {
                    camera.mouse(dx, dy);
                }
            },
            Event::WindowEvent { window_id, .. } if window_id != window.id() => {},
            Event::WindowEvent { ref event, .. } => match event {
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
                WindowEvent::KeyboardInput {
                    event: KeyEvent { physical_key: PhysicalKey::Code(key), state, .. },
                    ..
                } => match key {
                    KeyCode::KeyF => {
                        if *state == ElementState::Pressed {
                            voxel_gfx.toggle_polygon_mode();
                        }
                    },
                    other => {
                        // Different subsystems may handle keyboard events, so we can logically OR
                        // those handlers here to cascade the event until it is handled by the
                        // correct subsystem.
                        _ = camera.keyboard(*other, *state) || player.keyboard(*other, *state);
                    },
                },
                WindowEvent::MouseWheel { delta, .. } => {
                    camera.scroll(delta);
                },
                WindowEvent::MouseInput { button: MouseButton::Left, state, .. } => {
                    mouse_pressed = *state == ElementState::Pressed;
                },
                WindowEvent::Resized(physical_size) => {
                    log::info!("physical_size: {physical_size:?}");
                    surface_configured = true;

                    // PERF: This struct contains two u32s, so these are very cheap clones.
                    window_size = physical_size.to_owned();

                    surface_config.width = window_size.width;
                    surface_config.height = window_size.height;
                    surface.configure(&device, &surface_config);
                    voxel_gfx.depth_texture = voxel_gfx::depth_texture(&device, &surface_config);
                    camera.resize(physical_size.width, physical_size.height);
                },
                WindowEvent::RedrawRequested => {
                    window.request_redraw();
                    if !surface_configured {
                        return;
                    }

                    let now = Instant::now();
                    let delta_time = now - last_render_at;
                    last_render_at = now;

                    // if let Some(fps) = fps_tracker.tick(delta_time) {
                    //     println!("FPS: {fps}");
                    // }

                    player.update();
                    camera.update(delta_time, &queue, &world_bounds);

                    // TODO(perf): we shouldn't need to recalculate on every frame, we just need to
                    // detect when the current chunk has changed.
                    chunks_about = world.chunks_about(camera.orientation.position, VIEWABLE_CHUNKS);

                    let output = match surface.get_current_texture() {
                        Ok(texture) => texture,
                        Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                            log::warn!("Surface lost or outdated");
                            voxel_gfx.depth_texture =
                                voxel_gfx::depth_texture(&device, &surface_config);
                            camera.resize(window_size.width, window_size.height);
                            return;
                        },
                        Err(wgpu::SurfaceError::OutOfMemory) => {
                            log::error!("OutOfMemory");
                            control_flow.exit();
                            return;
                        },
                        Err(wgpu::SurfaceError::Timeout) => {
                            log::warn!("Surface timeout");
                            return;
                        },
                    };

                    render(output, &voxel_gfx, &camera, &vertex_buffers, &chunks_about);
                },
                _ => {},
            },
            _ => {},
        })
        .unwrap();
}

fn render(
    output: wgpu::SurfaceTexture,
    voxel_gfx: &VoxelGraphics,
    camera: &Camera,
    vertex_buffers: &Vec<VertexBuffer>,
    chunks_about: &ChunksAbout<'_>,
) {
    voxel_gfx.render(
        &output,
        &camera,
        vertex_buffers.iter().filter(|buffer| chunks_about.chunk_ids.contains(&buffer.chunk_id)),
    );
    output.present();
}
