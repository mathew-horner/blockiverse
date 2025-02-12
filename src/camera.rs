use std::f32::consts::FRAC_PI_2;
use std::time::Duration;

use cgmath::*;
use wgpu::util::DeviceExt;
use winit::dpi::PhysicalPosition;
use winit::event::*;
use winit::keyboard::KeyCode;

/// `cgmath` returns a perspective projection matrix in a format meant for OpenGL. WGPU needs a
/// different format, so we use this matrix to perform the necessary transformation.
#[rustfmt::skip]
pub const OPENGL_TO_WGPU_MATRIX: cgmath::Matrix4<f32> = cgmath::Matrix4::new(
    1.0, 0.0, 0.0, 0.0,
    0.0, 1.0, 0.0, 0.0,
    0.0, 0.0, 0.5, 0.5,
    0.0, 0.0, 0.0, 1.0,
);

const SAFE_FRAC_PI_2: f32 = FRAC_PI_2 - 0.0001;

pub struct Camera {
    pub orientation: Orientation,
    projection: Projection,
    controller: Controller,

    uniform: Uniform,
    buffer: wgpu::Buffer,
    pub bind_group_layout: wgpu::BindGroupLayout,
    pub bind_group: wgpu::BindGroup,
}

impl Camera {
    pub fn new(device: &wgpu::Device, surface_config: &wgpu::SurfaceConfiguration) -> Self {
        let orientation =
            Orientation::new((30.0, 15.0, 30.0), cgmath::Deg(45.0), cgmath::Deg(-20.0));

        let projection = Projection::new(
            surface_config.width,
            surface_config.height,
            cgmath::Deg(45.0),
            0.1,
            100.0,
        );

        let controller = Controller::new(4.0, 0.4);
        let mut uniform = Uniform::new();
        uniform.update_view_proj(&orientation, &projection);

        let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Camera Buffer"),
            contents: bytemuck::cast_slice(&[uniform]),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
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
            label: Some("Camera Bind Group Layout"),
        });

        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            layout: &bind_group_layout,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: buffer.as_entire_binding() }],
            label: Some("Camera Bind Group"),
        });

        Self { orientation, projection, controller, uniform, buffer, bind_group_layout, bind_group }
    }

    pub fn update(
        &mut self,
        delta_time: Duration,
        queue: &wgpu::Queue,
        world_bounds: &Vector3<f32>,
    ) {
        self.controller.update(&mut self.orientation, delta_time, world_bounds);
        self.uniform.update_view_proj(&self.orientation, &self.projection);
        queue.write_buffer(&self.buffer, 0, bytemuck::cast_slice(&[self.uniform]));
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.projection.resize(width, height);
    }

    pub fn keyboard(&mut self, key: KeyCode, state: ElementState) -> bool {
        self.controller.keyboard(key, state)
    }

    pub fn mouse(&mut self, mouse_dx: f64, mouse_dy: f64) {
        self.controller.mouse(mouse_dx, mouse_dy);
    }

    pub fn scroll(&mut self, delta: &MouseScrollDelta) {
        self.controller.scroll(delta);
    }
}

#[derive(Debug)]
pub struct Orientation {
    pub position: Vector3<f32>,
    pub last_position: Vector3<f32>,
    yaw: Rad<f32>,
    pitch: Rad<f32>,
}

impl Orientation {
    pub fn new<V: Into<Vector3<f32>>, Y: Into<Rad<f32>>, P: Into<Rad<f32>>>(
        position: V,
        yaw: Y,
        pitch: P,
    ) -> Self {
        Self {
            position: position.into(),
            last_position: Vector3::zero(),
            yaw: yaw.into(),
            pitch: pitch.into(),
        }
    }

    pub fn calc_matrix(&self) -> Matrix4<f32> {
        let (sin_pitch, cos_pitch) = self.pitch.0.sin_cos();
        let (sin_yaw, cos_yaw) = self.yaw.0.sin_cos();

        Matrix4::look_to_rh(
            cgmath::Point3::new(self.position.x, self.position.y, self.position.z),
            Vector3::new(cos_pitch * cos_yaw, sin_pitch, cos_pitch * sin_yaw).normalize(),
            Vector3::unit_y(),
        )
    }
}

pub struct Projection {
    aspect: f32,
    fovy: Rad<f32>,
    znear: f32,
    zfar: f32,
}

impl Projection {
    pub fn new<F: Into<Rad<f32>>>(width: u32, height: u32, fovy: F, znear: f32, zfar: f32) -> Self {
        Self { aspect: width as f32 / height as f32, fovy: fovy.into(), znear, zfar }
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.aspect = width as f32 / height as f32;
    }

    pub fn calc_matrix(&self) -> Matrix4<f32> {
        OPENGL_TO_WGPU_MATRIX * perspective(self.fovy, self.aspect, self.znear, self.zfar)
    }
}

#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Uniform {
    view_proj: [[f32; 4]; 4],
}

impl Uniform {
    pub fn new() -> Self {
        Self { view_proj: cgmath::Matrix4::identity().into() }
    }

    pub fn update_view_proj(&mut self, camera: &Orientation, projection: &Projection) {
        self.view_proj = (projection.calc_matrix() * camera.calc_matrix()).into()
    }
}

#[derive(Debug)]
pub struct Controller {
    amount_left: f32,
    amount_right: f32,
    amount_forward: f32,
    amount_backward: f32,
    amount_up: f32,
    amount_down: f32,
    rotate_horizontal: f32,
    rotate_vertical: f32,
    scroll: f32,
    speed: f32,
    speed_multiple: f32,
    sensitivity: f32,
}

impl Controller {
    pub fn new(speed: f32, sensitivity: f32) -> Self {
        Self {
            amount_left: 0.0,
            amount_right: 0.0,
            amount_forward: 0.0,
            amount_backward: 0.0,
            amount_up: 0.0,
            amount_down: 0.0,
            rotate_horizontal: 0.0,
            rotate_vertical: 0.0,
            scroll: 0.0,
            speed,
            speed_multiple: 1.0,
            sensitivity,
        }
    }

    pub fn keyboard(&mut self, key: KeyCode, state: ElementState) -> bool {
        let amount = if state == ElementState::Pressed { 1.0 } else { 0.0 };
        match key {
            KeyCode::KeyW => {
                self.amount_forward = amount;
                true
            },
            KeyCode::KeyS => {
                self.amount_backward = amount;
                true
            },
            KeyCode::KeyA => {
                self.amount_left = amount;
                true
            },
            KeyCode::KeyD => {
                self.amount_right = amount;
                true
            },
            KeyCode::KeyQ => {
                self.amount_up = amount;
                true
            },
            KeyCode::KeyZ => {
                self.amount_down = amount;
                true
            },
            KeyCode::ShiftLeft => {
                match state {
                    ElementState::Pressed => self.speed_multiple = 10.0,
                    ElementState::Released => self.speed_multiple = 1.0,
                };
                true
            },
            _ => false,
        }
    }

    pub fn mouse(&mut self, mouse_dx: f64, mouse_dy: f64) {
        self.rotate_horizontal = mouse_dx as f32;
        self.rotate_vertical = mouse_dy as f32;
    }

    pub fn scroll(&mut self, delta: &MouseScrollDelta) {
        self.scroll = match delta {
            // I'm assuming a line is about 100 pixels
            MouseScrollDelta::LineDelta(_, scroll) => -scroll * 0.5,
            MouseScrollDelta::PixelDelta(PhysicalPosition { y: scroll, .. }) => -*scroll as f32,
        };
    }

    pub fn update(
        &mut self,
        camera: &mut Orientation,
        delta_time: Duration,
        world_bounds: &Vector3<f32>,
    ) {
        camera.last_position = camera.position;

        let delta_secs = delta_time.as_secs_f32();
        let speed = self.speed * self.speed_multiple;

        // Move forward/backward and left/right
        let (yaw_sin, yaw_cos) = camera.yaw.0.sin_cos();
        let forward = Vector3::new(yaw_cos, 0.0, yaw_sin).normalize();
        let right = Vector3::new(-yaw_sin, 0.0, yaw_cos).normalize();
        camera.position +=
            forward * (self.amount_forward - self.amount_backward) * speed * delta_secs;
        camera.position += right * (self.amount_right - self.amount_left) * speed * delta_secs;

        // Move in/out (aka. "zoom")
        // Note: this isn't an actual zoom. The camera's position
        // changes when zooming. I've added this to make it easier
        // to get closer to an object you want to focus on.
        let (pitch_sin, pitch_cos) = camera.pitch.0.sin_cos();
        let scrollward =
            Vector3::new(pitch_cos * yaw_cos, pitch_sin, pitch_cos * yaw_sin).normalize();
        camera.position += scrollward * self.scroll * speed * self.sensitivity * delta_secs;
        self.scroll = 0.0;

        // Move up/down. Since we don't use roll, we can just
        // modify the y coordinate directly.
        camera.position.y += (self.amount_up - self.amount_down) * speed * delta_secs;

        // Rotate
        camera.yaw += Rad(self.rotate_horizontal) * self.sensitivity * delta_secs;
        camera.pitch += Rad(-self.rotate_vertical) * self.sensitivity * delta_secs;

        // If process_mouse isn't called every frame, these values
        // will not get set to zero, and the camera will rotate
        // when moving in a non cardinal direction.
        self.rotate_horizontal = 0.0;
        self.rotate_vertical = 0.0;

        // Keep the camera's angle from going too high/low.
        if camera.pitch < -Rad(SAFE_FRAC_PI_2) {
            camera.pitch = -Rad(SAFE_FRAC_PI_2);
        } else if camera.pitch > Rad(SAFE_FRAC_PI_2) {
            camera.pitch = Rad(SAFE_FRAC_PI_2);
        }

        camera.position.x = camera.position.x.max(0.0);
        camera.position.y = camera.position.y.max(0.0);
        camera.position.z = camera.position.z.max(0.0);
        camera.position.x = camera.position.x.min(world_bounds.x);
        camera.position.y = camera.position.y.min(world_bounds.y);
        camera.position.z = camera.position.z.min(world_bounds.z);
    }
}
