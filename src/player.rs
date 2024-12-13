use cgmath::{EuclideanSpace, Point3, Vector3};
use winit::event::ElementState;
use winit::keyboard::KeyCode;

pub struct Player {
    position: Point3<f32>,
    amount_forward: f32,
    amount_backward: f32,
    amount_left: f32,
    amount_right: f32,
}

impl Default for Player {
    fn default() -> Self {
        let mut position = Point3::origin();
        position.y += 1.0;
        Self {
            position,
            amount_forward: 0.0,
            amount_backward: 0.0,
            amount_left: 0.0,
            amount_right: 0.0,
        }
    }
}

impl Player {
    pub fn process_keyboard(&mut self, key: KeyCode, state: ElementState) -> bool {
        let amount = if state == ElementState::Pressed { 1.0 } else { 0.0 };
        match key {
            KeyCode::ArrowUp => {
                self.amount_forward = amount;
                true
            },
            KeyCode::ArrowDown => {
                self.amount_backward = amount;
                true
            },
            KeyCode::ArrowLeft => {
                self.amount_left = amount;
                true
            },
            KeyCode::ArrowRight => {
                self.amount_right = amount;
                true
            },
            _ => false,
        }
    }

    pub fn update(&mut self) {
        self.position += Vector3::new(1.0, 0.0, 0.0) * (self.amount_forward - self.amount_backward);
        self.position += Vector3::new(0.0, 1.0, 0.0) * (self.amount_left - self.amount_right);
    }
}
