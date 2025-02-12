use cgmath::Vector3;

use crate::cull_faces::{self, CullFaces};
use crate::vertex_buffer::Vertex;

const CUBE_FACE_COUNT: usize = 6;
const CUBE_FACE_VERTEX_COUNT: usize = 6;

pub const CUBE_VERTEX_COUNT: usize = CUBE_FACE_COUNT * CUBE_FACE_VERTEX_COUNT;

pub const CUBE_FACES: [CubeFace; CUBE_FACE_COUNT] = [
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

pub struct CubeFace {
    pub vertices: [[f32; 3]; CUBE_FACE_VERTEX_COUNT],
    pub normal: [f32; 3],
}

pub fn cube_at(offset: Vector3<f32>, color: [f32; 3], cull_faces: CullFaces) -> Vec<Vertex> {
    #[cfg(debug_render)]
    mod debug_colors {
        pub const RED: [f32; 3] = [1.0, 0.0, 0.0];
        pub const GREEN: [f32; 3] = [0.0, 1.0, 0.0];
        pub const BLUE: [f32; 3] = [0.0, 0.0, 1.0];
        pub const PURPLE: [f32; 3] = [1.0, 0.0, 1.0];
        pub const ORANGE: [f32; 3] = [1.0, 1.0, 0.0];
        pub const TEAL: [f32; 3] = [0.0, 1.0, 1.0];
    }

    let mut output = Vec::with_capacity(CUBE_VERTEX_COUNT);

    #[cfg(debug_render)]
    let mut idx = 0;

    for (face, cull_mask) in CUBE_FACES.into_iter().zip([
        cull_faces::FRONT,
        cull_faces::BACK,
        cull_faces::LEFT,
        cull_faces::RIGHT,
        cull_faces::TOP,
        cull_faces::BOTTOM,
    ]) {
        #[cfg(debug_render)]
        {
            idx += 1;
        }

        if cull_mask & cull_faces > 0 {
            continue;
        }

        #[cfg(debug_render)]
        let color = match idx {
            1 => debug_colors::RED,
            2 => debug_colors::GREEN,
            3 => debug_colors::BLUE,
            4 => debug_colors::PURPLE,
            5 => debug_colors::ORANGE,
            6 => debug_colors::TEAL,
            _ => unreachable!(),
        };

        for vertex in face.vertices {
            output.push(Vertex {
                position: [offset.x + vertex[0], offset.y + vertex[1], offset.z + vertex[2]],
                normal: face.normal,
                color,
            });
        }
    }
    output
}
