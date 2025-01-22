use std::time::{Duration, Instant};

use winit::event::*;
use winit::event_loop::EventLoop;
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::WindowBuilder;

use crate::player::Player;
use crate::renderer::Renderer;
use crate::world::{load_world, perlin_world, World};

mod camera;
mod cube;
mod player;
mod renderer;
mod util;
mod vertex_buffer;
mod world;

#[derive(Default)]
struct FpsTracker {
    ticks: u32,
    average: f64,
}

impl FpsTracker {
    const REPORT_AFTER_TICK_COUNT: u32 = 50;

    fn tick(&mut self, delta_time: Duration) -> Option<f64> {
        let delta_secs = delta_time.as_secs_f64();
        self.average = (self.average * self.ticks as f64 + delta_secs) / (self.ticks as f64 + 1.0);
        self.ticks += 1;

        if self.ticks == Self::REPORT_AFTER_TICK_COUNT {
            let fps = 1.0 / self.average;
            self.ticks = 0;
            self.average = 0.0;
            Some(fps)
        } else {
            None
        }
    }
}

#[tokio::main]
async fn main() {
    env_logger::init();

    let event_loop = EventLoop::new().unwrap();
    let window = WindowBuilder::new().with_title("blockiverse").build(&event_loop).unwrap();
    let mut window_size = window.inner_size();

    let (mut renderer, mut camera) = Renderer::init(&window).await;
    let mut player = Player::default();
    let mut mouse_pressed = false;
    let mut world = World::default();
    let mut fps_tracker = FpsTracker::default();

    // TODO: This should be configurable, but just make a perlin world for now.
    perlin_world(&mut world);

    let vertex_buffers = load_world(&renderer, &world);

    let mut surface_configured = false;
    let mut last_render_at = Instant::now();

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
                            renderer.toggle_polygon_mode();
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
                    renderer.resize(window_size.clone());

                    camera.resize(physical_size.width, physical_size.height);
                },
                WindowEvent::RedrawRequested => {
                    window.request_redraw();
                    if !surface_configured {
                        return;
                    }

                    let now = Instant::now();
                    let delta_time = now - last_render_at;

                    if let Some(fps) = fps_tracker.tick(delta_time) {
                        println!("FPS: {fps}");
                    }

                    last_render_at = now;
                    player.update();
                    camera.update(delta_time, &renderer.queue);

                    match renderer.render(&camera, &vertex_buffers) {
                        Ok(_) => {},
                        Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                            renderer.resize(window_size.clone());
                            camera.resize(window_size.width, window_size.height);
                        },
                        Err(wgpu::SurfaceError::OutOfMemory) => {
                            log::error!("OutOfMemory");
                            control_flow.exit();
                        },
                        Err(wgpu::SurfaceError::Timeout) => {
                            log::warn!("Surface timeout")
                        },
                    }
                },
                _ => {},
            },
            _ => {},
        })
        .unwrap();
}
