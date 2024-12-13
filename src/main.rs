use std::time::Instant;

use noise::utils::{NoiseMapBuilder, PlaneMapBuilder};
use noise::Perlin;
use winit::event::*;
use winit::event_loop::EventLoop;
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::WindowBuilder;

use crate::engine::{load_world, Engine};
use crate::world::{Block, World};

mod camera;
mod engine;
mod player;
mod util;
mod vertex_buffer;
mod world;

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

#[tokio::main]
async fn main() {
    env_logger::init();
    let event_loop = EventLoop::new().unwrap();
    let window = WindowBuilder::new().with_title("my-craft").build(&event_loop).unwrap();

    let mut engine = Engine::new(&window).await;
    let mut world = World::empty();
    perlin_world(&mut world);
    load_world(&mut engine, &world);

    let mut surface_configured = false;
    let mut last_render_time = Instant::now();

    event_loop
        .run(move |event, control_flow| match event {
            Event::DeviceEvent { event: DeviceEvent::MouseMotion { delta }, .. } => {
                if engine.mouse_pressed {
                    engine.camera_controller.process_mouse(delta.0, delta.1)
                }
            },
            Event::WindowEvent { ref event, window_id } if window_id == engine.window().id() => {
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
                            engine.window().request_redraw();
                            if !surface_configured {
                                return;
                            }

                            let now = Instant::now();
                            let dt = now - last_render_time;
                            last_render_time = now;
                            engine.update(dt);

                            match engine.render() {
                                Ok(_) => {},
                                Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                                    engine.resize(engine.size)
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
                }
            },
            _ => {},
        })
        .unwrap();
}
