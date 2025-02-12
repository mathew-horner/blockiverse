use std::time::Duration;

use cgmath::{EuclideanSpace, Point3, Vector3};
use winit::event::ElementState;
use winit::keyboard::KeyCode;

use crate::cube::{cube_at, CUBE_VERTEX_COUNT};
use crate::cull_faces;
use crate::vertex_buffer::Vertex;

pub struct Player {
    position: Vector3<f32>,
    speed: f32,
    moving_forward: bool,
    moving_backward: bool,
    moving_left: bool,
    moving_right: bool,
    buffer: wgpu::Buffer,
}

impl Player {
    pub fn new(
        position: Vector3<f32>,
        speed: f32,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
    ) -> Self {
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Player Vertex Buffer"),
            size: (std::mem::size_of::<Vertex>() * CUBE_VERTEX_COUNT) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let player = Self {
            position,
            speed,
            moving_forward: false,
            moving_backward: false,
            moving_left: false,
            moving_right: false,
            buffer,
        };
        player.write_mesh(queue);
        player
    }

    pub fn keyboard(&mut self, key: KeyCode, state: ElementState) -> bool {
        match key {
            KeyCode::ArrowUp => {
                self.moving_forward = state.is_pressed();
                true
            },
            KeyCode::ArrowDown => {
                self.moving_backward = state.is_pressed();
                true
            },
            KeyCode::ArrowLeft => {
                self.moving_left = state.is_pressed();
                true
            },
            KeyCode::ArrowRight => {
                self.moving_right = state.is_pressed();
                true
            },
            _ => false,
        }
    }

    pub fn update(&mut self, delta_time: Duration, queue: &wgpu::Queue) {
        #[inline]
        fn amount(is_moving: bool) -> f32 {
            if is_moving {
                1.0
            } else {
                0.0
            }
        }

        // Don't waste any time computing the new position and rewriting GPU memory if
        // no input is being supplied
        if !(self.moving_forward || self.moving_backward || self.moving_left || self.moving_right) {
            return;
        }

        let amount_x = amount(self.moving_left) - amount(self.moving_right);
        let amount_z = amount(self.moving_forward) - amount(self.moving_backward);

        let delta_secs = delta_time.as_secs_f32();
        self.position += Vector3::unit_x() * amount_x * delta_secs * self.speed;
        self.position += Vector3::unit_z() * amount_z * delta_secs * self.speed;

        self.write_mesh(queue);
    }

    fn write_mesh(&self, queue: &wgpu::Queue) {
        let vertices = cube_at(self.position, [255.0, 255.0, 255.0], cull_faces::NONE);
        queue.write_buffer(&self.buffer, 0, bytemuck::cast_slice(&vertices));
    }

    pub fn render(&self, render_pass: &mut wgpu::RenderPass<'_>) {
        render_pass.set_vertex_buffer(0, self.buffer.slice(..));
        render_pass.draw(0..CUBE_VERTEX_COUNT as u32, 0..1);
    }
}
