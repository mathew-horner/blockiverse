use std::collections::HashSet;

use cgmath::{Point3, Vector2, Vector3};
use noise::utils::{NoiseMapBuilder, PlaneMapBuilder};
use noise::Perlin;
use rayon::iter::{ParallelBridge, ParallelIterator};

use crate::cube::{cube_at, CUBE_FACES, CUBE_VERTEX_COUNT};
use crate::cull_faces;
use crate::vertex_buffer::{Vertex, VertexBuffer};

pub const WORLD_CHUNK_Z_COUNT: usize = 20;
pub const WORLD_CHUNK_Y_COUNT: usize = 1;
pub const WORLD_CHUNK_X_COUNT: usize = 20;

pub struct World {
    pub chunks: Vec<Vec<Vec<Chunk>>>,
}

impl World {
    fn iter_chunks(&self) -> impl Iterator<Item = (&Chunk, Vector3<usize>)> {
        self.chunks.iter().enumerate().flat_map(|(z, a)| {
            a.iter().enumerate().flat_map(move |(y, b)| {
                b.iter().enumerate().map(move |(x, chunk)| (chunk, Vector3::new(x, y, z)))
            })
        })
    }

    pub fn chunks_about<'a>(&'a self, position: Point3<f32>, distance: u32) -> ChunksAbout<'a> {
        let x = position.x.floor() as usize / CHUNK_SIZE;
        let y = position.y.floor() as usize / CHUNK_SIZE;
        let z = position.z.floor() as usize / CHUNK_SIZE;
        let center = &self.chunks[z][y][x];

        // TODO: reconcile u32 vs usize
        let distance = distance as usize;
        let mut chunks = Vec::with_capacity(
            distance.min(WORLD_CHUNK_X_COUNT)
                * distance.min(WORLD_CHUNK_Y_COUNT)
                * distance.min(WORLD_CHUNK_Z_COUNT),
        );

        // distance is unsigned in the parameter list because it makes no sense for it
        // to be negative, even if we need it unsigned in the implementation.
        let distance = distance as i32;
        let range = -(distance / 2)..=(distance / 2);

        // TODO(perf): there is a smarter way to do this than checked_sub else continue
        // or break, we should be able to mathematically determine the in bounds chunks.
        for dz in range.clone() {
            let z = z as i32 + dz;
            if z < 0 || z >= WORLD_CHUNK_Z_COUNT as i32 {
                continue;
            }
            for dy in range.clone() {
                let y = y as i32 + dy;
                if y < 0 || y >= WORLD_CHUNK_Y_COUNT as i32 {
                    continue;
                }
                for dx in range.clone() {
                    let x = x as i32 + dx;
                    if x < 0 || x >= WORLD_CHUNK_X_COUNT as i32 {
                        continue;
                    }
                    chunks.push(&self.chunks[z as usize][y as usize][x as usize]);
                }
            }
        }

        let chunk_ids = HashSet::from_iter(chunks.iter().map(|chunk| chunk.id));
        ChunksAbout { center, chunks, chunk_ids }
    }

    pub fn surface_height(&self, position: Vector2<u32>) -> u32 {
        let chunk_x = position.x as usize / CHUNK_SIZE;
        let inner_x = position.x as usize % CHUNK_SIZE;
        let chunk_z = position.y as usize / CHUNK_SIZE;
        let inner_z = position.y as usize % CHUNK_SIZE;

        for chunk_y in (0..WORLD_CHUNK_Y_COUNT).rev() {
            let chunk = &self.chunks[chunk_x][chunk_y][chunk_z];
            for inner_y in (0..CHUNK_SIZE).rev() {
                if chunk.data[inner_x][inner_y][inner_z].is_some() {
                    // TODO: don't usize -> u32
                    return (chunk_y * CHUNK_SIZE + inner_y) as u32;
                }
            }
        }

        0
    }
}

pub struct ChunksAbout<'a> {
    pub center: &'a Chunk,
    pub chunks: Vec<&'a Chunk>,
    pub chunk_ids: HashSet<u32>,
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

pub const CHUNK_SIZE: usize = 16;

pub struct Chunk {
    pub id: u32,
    // ~32 KiB
    pub data: [[[Option<Block>; CHUNK_SIZE]; CHUNK_SIZE]; CHUNK_SIZE],
}

impl std::fmt::Debug for Chunk {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Chunk").field("id", &self.id).finish()
    }
}

impl Chunk {
    fn new(id: u32) -> Self {
        Self { id, data: Default::default() }
    }

    fn iter_blocks(&self) -> impl Iterator<Item = (&Block, Vector3<usize>)> {
        self.data.iter().enumerate().flat_map(|(z, a)| {
            a.iter().enumerate().flat_map(move |(y, b)| {
                b.iter().enumerate().filter_map(move |(x, block)| {
                    // filter out None blocks
                    block.as_ref().map(|block| (block, Vector3::new(x, y, z)))
                })
            })
        })
    }
}

#[expect(unused)]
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

#[expect(unused)]
pub fn flat_grassy_world(world: &mut World) {
    let chunks = world
        .chunks
        .iter_mut()
        .map(|yx_plane| yx_plane.get_mut(0).unwrap())
        .flat_map(|row| row.iter_mut());

    for chunk in chunks {
        for x in 0..CHUNK_SIZE {
            for z in 0..CHUNK_SIZE {
                chunk.data[z][0][x] = Some(Block::Grass);
            }
        }
    }
}

pub fn perlin_world(world: &mut World) {
    const MAX_TERRAIN_HEIGHT: f64 = 16.0;

    let perlin = Perlin::default();
    let world_x_size = WORLD_CHUNK_X_COUNT * CHUNK_SIZE;
    let world_z_size = WORLD_CHUNK_Z_COUNT * CHUNK_SIZE;
    let plane_map = PlaneMapBuilder::new(perlin).set_size(world_x_size, world_z_size).build();

    for chunk_z_idx in 0..WORLD_CHUNK_Z_COUNT {
        for chunk_x_idx in 0..WORLD_CHUNK_X_COUNT {
            let chunk = &mut world.chunks[chunk_z_idx][0][chunk_x_idx];
            let chunk_worldspace_origin_z = chunk_z_idx * CHUNK_SIZE;
            let chunk_worldspace_origin_x = chunk_x_idx * CHUNK_SIZE;

            for block_z_idx in 0..CHUNK_SIZE {
                for block_x_idx in 0..CHUNK_SIZE {
                    let block_worldspace_z = chunk_worldspace_origin_z + block_z_idx;
                    let block_worldspace_x = chunk_worldspace_origin_x + block_x_idx;
                    let value = plane_map.get_value(block_worldspace_x, block_worldspace_z);
                    let value = (value + 1.0) / 2.0;
                    let height = MAX_TERRAIN_HEIGHT * value;

                    for y in 0..height as usize {
                        chunk.data[block_z_idx][y][block_x_idx] = Some(Block::Grass);
                    }
                }
            }
        }
    }
}

pub fn load_world(world: &World, device: &wgpu::Device, queue: &wgpu::Queue) -> Vec<VertexBuffer> {
    // cubes per chunk * vertices per cube
    const VERTEX_BUFFER_CAPACITY: usize = CHUNK_SIZE * CHUNK_SIZE * CHUNK_SIZE * CUBE_VERTEX_COUNT;

    let vertex_buffers = world
        .iter_chunks()
        .par_bridge()
        .map(|(chunk, chunk_offset)| {
            let vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Vertex Buffer"),
                size: (std::mem::size_of::<Vertex>() * VERTEX_BUFFER_CAPACITY) as u64,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });

            let mut vertices = Vec::new();

            for (block, block_offset) in chunk.iter_blocks() {
                let position = Vector3::new(
                    (chunk_offset.x * crate::world::CHUNK_SIZE) as f32 + block_offset.x as f32,
                    (chunk_offset.y * crate::world::CHUNK_SIZE) as f32 + block_offset.y as f32,
                    (chunk_offset.z * crate::world::CHUNK_SIZE) as f32 + block_offset.z as f32,
                );

                vertices.extend(cube_at(position, block.shader_color(), cull_faces::NONE));
            }

            queue.write_buffer(&vertex_buffer, 0, bytemuck::cast_slice(&vertices));
            VertexBuffer { buffer: vertex_buffer, chunk_id: chunk.id, count: vertices.len() as u32 }
        })
        .collect();

    queue.submit([]);
    vertex_buffers
}
