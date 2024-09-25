use cgmath::{Rotation3, SquareMatrix};
use winit::event::{ElementState, KeyEvent, WindowEvent};
use winit::keyboard::{KeyCode, PhysicalKey};

// `cgmath` creates projection matrices that are meant for use with OpenGL.
// This matrix transforms those matrices into ones that can be used by wgpu.
#[rustfmt::skip]
pub const OPENGL_TO_WGPU_MATRIX: cgmath::Matrix4<f32> = cgmath::Matrix4::new(
    1.0, 0.0, 0.0, 0.0,
    0.0, 1.0, 0.0, 0.0,
    0.0, 0.0, 0.5, 0.5,
    0.0, 0.0, 0.0, 1.0,
);

pub struct Camera {
    pub eye: cgmath::Point3<f32>,
    pub rot: cgmath::Quaternion<f32>,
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
        self.view_proj = (OPENGL_TO_WGPU_MATRIX
            * cgmath::Matrix4::<f32>::from(camera.rot)
            * camera.view_projection_matrix())
        .into();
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
    is_pitch_up: bool,
    is_pitch_down: bool,
    is_yaw_left: bool,
    is_yaw_right: bool,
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
            is_pitch_up: false,
            is_pitch_down: false,
            is_yaw_left: false,
            is_yaw_right: false,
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
                    KeyCode::KeyW => {
                        self.is_forward_pressed = is_pressed;
                        return true;
                    },
                    KeyCode::KeyA => {
                        self.is_left_pressed = is_pressed;
                        return true;
                    },
                    KeyCode::KeyS => {
                        self.is_backward_pressed = is_pressed;
                        return true;
                    },
                    KeyCode::KeyD => {
                        self.is_right_pressed = is_pressed;
                        return true;
                    },
                    KeyCode::ArrowUp => {
                        self.is_pitch_up = is_pressed;
                        return true;
                    },
                    KeyCode::ArrowDown => {
                        self.is_pitch_down = is_pressed;
                        return true;
                    },
                    KeyCode::ArrowLeft => {
                        self.is_yaw_left = is_pressed;
                        return true;
                    },
                    KeyCode::ArrowRight => {
                        self.is_yaw_right = is_pressed;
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
        if self.is_forward_pressed {
            camera.eye.z -= 1.0 * self.speed;
        }
        if self.is_backward_pressed {
            camera.eye.z += 1.0 * self.speed;
        }
        if self.is_left_pressed {
            camera.eye.x -= 1.0 * self.speed;
        }
        if self.is_right_pressed {
            camera.eye.x += 1.0 * self.speed;
        }
        if self.is_up_pressed {
            camera.eye.y += 1.0 * self.speed;
        }
        if self.is_down_pressed {
            camera.eye.y -= 1.0 * self.speed;
        }
        if self.is_pitch_up {
            let axis = cgmath::Vector3::unit_x();
            let angle = cgmath::Rad(std::f32::consts::PI / 64.0);
            let rotation_quat = cgmath::Quaternion::from_axis_angle(axis, angle);
            camera.rot = camera.rot * rotation_quat;
        }
        if self.is_pitch_down {
            let axis = cgmath::Vector3::unit_x();
            let angle = cgmath::Rad(-(std::f32::consts::PI / 64.0));
            let rotation_quat = cgmath::Quaternion::from_axis_angle(axis, angle);
            camera.rot = camera.rot * rotation_quat;
        }
        if self.is_yaw_left {
            let axis = cgmath::Vector3::unit_y();
            let angle = cgmath::Rad(std::f32::consts::PI / 64.0);
            let rotation_quat = cgmath::Quaternion::from_axis_angle(axis, angle);
            camera.rot = camera.rot * rotation_quat;
        }
        if self.is_yaw_right {
            let axis = cgmath::Vector3::unit_y();
            let angle = cgmath::Rad(-(std::f32::consts::PI / 64.0));
            let rotation_quat = cgmath::Quaternion::from_axis_angle(axis, angle);
            camera.rot = camera.rot * rotation_quat;
        }
    }
}
