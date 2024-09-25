pub const CHUNK_SIZE: usize = 16;
pub const WORLD_CHUNK_LENGTH: usize = 10;
pub const WORLD_CHUNK_HEIGHT: usize = 5;
pub const WORLD_CHUNK_WIDTH: usize = 10;

pub struct World {
    pub chunks: Vec<Vec<Vec<Chunk>>>,
}

impl World {
    pub fn empty() -> Self {
        let mut id = 0;
        let chunks = (0..WORLD_CHUNK_LENGTH)
            .map(|_| {
                (0..WORLD_CHUNK_HEIGHT)
                    .map(|_| {
                        (0..WORLD_CHUNK_WIDTH)
                            .map(|_| {
                                id += 1;
                                Chunk::new(id)
                            })
                            .collect()
                    })
                    .collect()
            })
            .collect();

        Self { chunks }
    }
}

pub struct Chunk {
    pub id: u32,
    pub data: [[[Option<Block>; CHUNK_SIZE]; CHUNK_SIZE]; CHUNK_SIZE],
}

impl Chunk {
    fn new(id: u32) -> Self {
        Self { id, data: Default::default() }
    }
}

pub enum Block {
    Grass = 1,
    Dirt,
}

impl Block {
    pub fn shader_color(&self) -> [f32; 3] {
        match self {
            Self::Grass => [0.0, 1.0, 0.0],
            Self::Dirt => [0.6, 0.2, 0.2],
        }
    }
}

pub fn flat_world(world: &mut World) {
    for chunk in world.chunks.iter_mut().map(|a| a.get_mut(0).unwrap()).flat_map(|b| b.iter_mut()) {
        for x in 0..CHUNK_SIZE {
            for z in 0..CHUNK_SIZE {
                chunk.data[z][0][x] = Some(Block::Grass);
            }
        }
    }
}
