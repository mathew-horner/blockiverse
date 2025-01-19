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
        let amount_forward = if self.moving_forward { 1.0 } else { 0.0 };
        let amount_backward = if self.moving_backward { 1.0 } else { 0.0 };
        let amount_left = if self.moving_left { 1.0 } else { 0.0 };
        let amount_right = if self.moving_right { 1.0 } else { 0.0 };
        self.position += Vector3::new(1.0, 0.0, 0.0) * (amount_forward - amount_backward);
        self.position += Vector3::new(0.0, 1.0, 0.0) * (amount_left - amount_right);
    }
}
