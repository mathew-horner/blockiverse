use cgmath::SquareMatrix;
use winit::event::{ElementState, KeyEvent, WindowEvent};
use winit::keyboard::{KeyCode, PhysicalKey};

/// `cgmath` creates projection matrices that are meant for use with OpenGL.
/// This matrix transforms those matrices into ones that can be used by wgpu.
#[rustfmt::skip]
pub const OPENGL_TO_WGPU_MATRIX: cgmath::Matrix4<f32> = cgmath::Matrix4::new(
    1.0, 0.0, 0.0, 0.0,
    0.0, 1.0, 0.0, 0.0,
    0.0, 0.0, 0.5, 0.5,
    0.0, 0.0, 0.0, 1.0,
);

pub struct Camera {
    pub eye: cgmath::Point3<f32>,
    pub up: cgmath::Vector3<f32>,
    pub aspect: f32,
    pub fovy: f32,
    pub znear: f32,
    pub zfar: f32,
}

impl Camera {
    fn view_projection_matrix(&self) -> cgmath::Matrix4<f32> {
        let target = cgmath::Point3 {
            // This makes sure that the camera is always pointed forward along the Z-axis. This is
            // simple, and will be replaced with a proper rotating camera later.
            z: self.eye.z - 1.0,

            ..self.eye
        };
        let view = cgmath::Matrix4::look_at_rh(self.eye, target, self.up);
        let proj = cgmath::perspective(cgmath::Deg(self.fovy), self.aspect, self.znear, self.zfar);
        proj * view
    }
}

#[repr(C)]
#[derive(Debug, Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
pub struct CameraUniform {
    view_proj: [[f32; 4]; 4],
}

impl CameraUniform {
    pub fn new() -> Self {
        Self { view_proj: cgmath::Matrix4::identity().into() }
    }

    pub fn update(&mut self, camera: &Camera) {
        self.view_proj = (OPENGL_TO_WGPU_MATRIX * camera.view_projection_matrix()).into();
    }
}

pub struct CameraController {
    speed: f32,
    is_up_pressed: bool,
    is_down_pressed: bool,
    is_forward_pressed: bool,
    is_backward_pressed: bool,
    is_left_pressed: bool,
    is_right_pressed: bool,
}

impl CameraController {
    pub fn new(speed: f32) -> Self {
        Self {
            speed,
            is_up_pressed: false,
            is_down_pressed: false,
            is_forward_pressed: false,
            is_backward_pressed: false,
            is_left_pressed: false,
            is_right_pressed: false,
        }
    }

    pub fn input(&mut self, event: &WindowEvent) -> bool {
        match event {
            WindowEvent::KeyboardInput {
                event: KeyEvent { state, physical_key: PhysicalKey::Code(keycode), .. },
                ..
            } => {
                let is_pressed = *state == ElementState::Pressed;
                match keycode {
                    KeyCode::KeyQ => {
                        self.is_up_pressed = is_pressed;
                        return true;
                    },
                    KeyCode::KeyZ => {
                        self.is_down_pressed = is_pressed;
                        return true;
                    },
                    KeyCode::KeyW | KeyCode::ArrowUp => {
                        self.is_forward_pressed = is_pressed;
                        return true;
                    },
                    KeyCode::KeyA | KeyCode::ArrowLeft => {
                        self.is_left_pressed = is_pressed;
                        return true;
                    },
                    KeyCode::KeyS | KeyCode::ArrowDown => {
                        self.is_backward_pressed = is_pressed;
                        return true;
                    },
                    KeyCode::KeyD | KeyCode::ArrowRight => {
                        self.is_right_pressed = is_pressed;
                        return true;
                    },
                    _ => {},
                }
            },
            _ => {},
        };
        false
    }

    pub fn update(&self, camera: &mut Camera) {
        let mut eye = camera.eye.clone();
        if self.is_forward_pressed {
            eye.z -= 1.0 * self.speed;
        }
        if self.is_backward_pressed {
            eye.z += 1.0 * self.speed;
        }
        if self.is_left_pressed {
            eye.x -= 1.0 * self.speed;
        }
        if self.is_right_pressed {
            eye.x += 1.0 * self.speed;
        }
        if self.is_up_pressed {
            eye.y += 1.0 * self.speed;
        }
        if self.is_down_pressed {
            eye.y -= 1.0 * self.speed;
        }
        camera.eye = eye;
    }
}
