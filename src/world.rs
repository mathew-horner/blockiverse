pub const CHUNK_SIZE: usize = 16;

pub const WORLD_CHUNK_Z_COUNT: usize = 20;
pub const WORLD_CHUNK_Y_COUNT: usize = 1;
pub const WORLD_CHUNK_X_COUNT: usize = 20;

pub struct World {
    pub chunks: Vec<Vec<Vec<Chunk>>>,
}

impl Default for World {
    fn default() -> Self {
        let mut id = 0;
        let chunks = (0..WORLD_CHUNK_Z_COUNT)
            .map(|_| {
                (0..WORLD_CHUNK_Y_COUNT)
                    .map(|_| {
                        (0..WORLD_CHUNK_X_COUNT)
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
            Self::Grass => [0.0, 0.7, 0.2],
            Self::Dirt => [0.6, 0.2, 0.2],
        }
    }
}
