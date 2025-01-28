use cgmath::{EuclideanSpace, Point3, Vector3};
use winit::event::ElementState;
use winit::keyboard::KeyCode;

pub struct Player {
    position: Point3<f32>,
    moving_forward: bool,
    moving_backward: bool,
    moving_left: bool,
    moving_right: bool,
}

impl Default for Player {
    fn default() -> Self {
        let mut position = Point3::origin();
        position.y += 1.0;
        Self {
            position,
            moving_forward: false,
            moving_backward: false,
            moving_left: false,
            moving_right: false,
        }
    }
}

impl Player {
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

    pub fn update(&mut self) {
        #[inline]
        fn amount(is_moving: bool) -> f32 {
            if is_moving {
                1.0
            } else {
                0.0
            }
        }

        let amount_x = amount(self.moving_forward) - amount(self.moving_backward);
        let amount_y = amount(self.moving_left) - amount(self.moving_right);
        self.position += Vector3::unit_x() * amount_x;
        self.position += Vector3::unit_y() * amount_y;
    }

    pub fn render(&self, render_pass: &mut wgpu::RenderPass<'_>) {}
}
