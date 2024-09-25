use winit::event::*;
use winit::event_loop::EventLoop;
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::WindowBuilder;

use crate::engine::{load_world, Engine};
use crate::world::{Block, World};

mod camera;
mod engine;
mod vertex_buffer;
mod world;

/// Generate a world that is simply flat grass across the plane where y = 0.
fn flat_grassy_world(world: &mut World) {
    let chunks = world
        .chunks
        .iter_mut()
        .map(|yx_plane| yx_plane.get_mut(0).unwrap())
        .flat_map(|x_row| x_row.iter_mut());

    for chunk in chunks {
        for x in 0..crate::world::CHUNK_SIZE {
            for z in 0..crate::world::CHUNK_SIZE {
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
    flat_grassy_world(&mut world);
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
                                // Tell winit that we want another frame after this one.
                                engine.window().request_redraw();

                                if !surface_configured {
                                    return;
                                }

                                engine.update();
                                match engine.render() {
                                    Ok(_) => {},
                                    // Reconfigure the surface if it's lost or outdated.
                                    Err(
                                        wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated,
                                    ) => engine.resize(engine.size),
                                    // The system is out of memory, we should probably quit.
                                    Err(wgpu::SurfaceError::OutOfMemory) => {
                                        log::error!("OutOfMemory");
                                        control_flow.exit();
                                    },
                                    // This happens when the frame takes too long to present.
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
