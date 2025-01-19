use std::time::Instant;

use noise::utils::{NoiseMapBuilder, PlaneMapBuilder};
use noise::Perlin;
use player::Player;
use renderer::Renderer;
use vertex_buffer::{Vertex, VertexBuffer};
use winit::event::*;
use winit::event_loop::EventLoop;
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::WindowBuilder;

use crate::world::{Block, World};

mod camera;
mod player;
mod renderer;
mod util;
mod vertex_buffer;
mod world;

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

#[tokio::main]
async fn main() {
    env_logger::init();

    let event_loop = EventLoop::new().unwrap();
    let window = WindowBuilder::new().with_title("my-craft").build(&event_loop).unwrap();
    let window_id = window.id();
    let mut window_size = window.inner_size();

    let (mut renderer, mut camera) = Renderer::init(&window).await;
    let mut player = Player::default();
    let mut mouse_pressed = false;

    let mut world = World::empty();
    perlin_world(&mut world);
    let vertex_buffers = load_world(&renderer, &world);

    let mut surface_configured = false;
    let mut last_render_time = Instant::now();

    event_loop
        .run(|event, control_flow| match event {
            Event::DeviceEvent { event: DeviceEvent::MouseMotion { delta }, .. } => {
                if mouse_pressed {
                    camera.process_mouse(delta.0, delta.1)
                }
            },
            Event::WindowEvent { ref event, window_id: target_window_id }
                if target_window_id == window_id =>
            {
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
                            _ = camera.process_keyboard(*other, *state)
                                || player.process_keyboard(*other, *state);
                        },
                    },
                    WindowEvent::MouseWheel { delta, .. } => {
                        camera.process_scroll(delta);
                    },
                    WindowEvent::MouseInput { button: MouseButton::Left, state, .. } => {
                        mouse_pressed = *state == ElementState::Pressed;
                    },
                    WindowEvent::Resized(physical_size) => {
                        log::info!("physical_size: {physical_size:?}");
                        surface_configured = true;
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
                        let dt = now - last_render_time;
                        last_render_time = now;
                        player.update();
                        camera.update(dt, &renderer.queue);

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
                }
            },
            _ => {},
        })
        .unwrap();
}

#[allow(unused)]
fn flat_grassy_world(world: &mut World) {
    let chunks = world
        .chunks
        .iter_mut()
        .map(|yx_plane| yx_plane.get_mut(0).unwrap())
        .flat_map(|row| row.iter_mut());

    for chunk in chunks {
        for x in 0..crate::world::CHUNK_SIZE {
            for z in 0..crate::world::CHUNK_SIZE {
                chunk.data[z][0][x] = Some(Block::Grass);
            }
        }
    }
}

fn perlin_world(world: &mut World) {
    const MAX_TERRAIN_HEIGHT: f64 = 16.0;

    let perlin = Perlin::default();
    let world_x_size = crate::world::WORLD_CHUNK_X_COUNT * crate::world::CHUNK_SIZE;
    let world_z_size = crate::world::WORLD_CHUNK_Z_COUNT * crate::world::CHUNK_SIZE;
    let plane_map = PlaneMapBuilder::new(perlin).set_size(world_x_size, world_z_size).build();

    for chunk_z_idx in 0..crate::world::WORLD_CHUNK_Z_COUNT {
        for chunk_x_idx in 0..crate::world::WORLD_CHUNK_X_COUNT {
            let chunk = &mut world.chunks[chunk_z_idx][0][chunk_x_idx];
            let chunk_worldspace_origin_z = chunk_z_idx * crate::world::CHUNK_SIZE;
            let chunk_worldspace_origin_x = chunk_x_idx * crate::world::CHUNK_SIZE;

            for block_z_idx in 0..crate::world::CHUNK_SIZE {
                for block_x_idx in 0..crate::world::CHUNK_SIZE {
                    let block_worldspace_z = chunk_worldspace_origin_z + block_z_idx;
                    let block_worldspace_x = chunk_worldspace_origin_x + block_x_idx;
                    let value = plane_map.get_value(block_worldspace_x, block_worldspace_z);
                    let value = (value + 1.0) / 2.0;
                    let height = MAX_TERRAIN_HEIGHT * value;

                    for y in 0..height as usize {
                        chunk.data[block_z_idx][y][block_x_idx] = Some(Block::Grass);
                    }
                }
            }
        }
    }
}

pub fn load_world(renderer: &Renderer, world: &World) -> Vec<VertexBuffer> {
    const VERTEX_BUFFER_CAPACITY: usize = 65536 * 4;

    let mut vertex_buffers = Vec::new();
    for (chunk_z_offset, a) in world.chunks.iter().enumerate() {
        for (chunk_y_offset, b) in a.iter().enumerate() {
            for (chunk_x_offset, chunk) in b.iter().enumerate() {
                let vertex_buffer = renderer.device.create_buffer(&wgpu::BufferDescriptor {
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

                renderer.queue.write_buffer(&vertex_buffer, 0, bytemuck::cast_slice(&vertices));
                renderer.queue.submit([]);

                vertex_buffers.push(VertexBuffer {
                    buffer: vertex_buffer,
                    chunk_id: chunk.id,
                    count: vertices.len() as u32,
                });
            }
        }
    }
    vertex_buffers
}
