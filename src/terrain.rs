use crate::constants::*;
use macroquad::miniquad::{Comparison, PipelineParams, UniformDesc, UniformType};
use macroquad::prelude::*;
use std::collections::HashMap;

const CHUNK_SIZE: f32 = TERRAIN_CELL_SIZE * TERRAIN_CHUNK_CELLS as f32;
const VIEW_DISTANCE: f32 = CHUNK_SIZE * TERRAIN_VIEW_CHUNKS as f32;

const LOW_COLOR: Vec3 = Vec3::new(0.30, 0.30, 0.30);
const HIGH_COLOR: Vec3 = Vec3::new(0.66, 0.66, 0.66);

// Same as macroquad's default shader, plus fading into the sky colour with distance so the
// edge of the generated ground is never visible.
const VERTEX_SHADER: &str = r#"#version 100
attribute vec3 position;
attribute vec4 color0;

varying lowp vec4 color;
varying highp float fog;

uniform mat4 Model;
uniform mat4 Projection;
uniform vec3 CameraPosition;
uniform vec2 FogRange;

void main() {
    vec4 world = Model * vec4(position, 1);
    gl_Position = Projection * world;
    color = color0 / 255.0;
    fog = smoothstep(FogRange.x, FogRange.y, distance(world.xyz, CameraPosition));
}"#;

const FRAGMENT_SHADER: &str = r#"#version 100
varying lowp vec4 color;
varying highp float fog;

uniform lowp vec3 FogColor;

void main() {
    gl_FragColor = vec4(mix(color.rgb, FogColor, fog), color.a);
}"#;

/// Endless low-poly rolling hills, generated in chunks around a centre point.
pub struct Terrain {
    chunks: HashMap<(i32, i32), Mesh>,
    material: Material,
}

impl Terrain {
    pub fn new() -> Self {
        let material = load_material(
            ShaderSource::Glsl {
                vertex: VERTEX_SHADER,
                fragment: FRAGMENT_SHADER,
            },
            MaterialParams {
                pipeline_params: PipelineParams {
                    depth_write: true,
                    depth_test: Comparison::LessOrEqual,
                    ..Default::default()
                },
                uniforms: vec![
                    UniformDesc::new("CameraPosition", UniformType::Float3),
                    UniformDesc::new("FogRange", UniformType::Float2),
                    UniformDesc::new("FogColor", UniformType::Float3),
                ],
                ..Default::default()
            },
        )
        .expect("terrain shader should compile");

        Self {
            chunks: HashMap::new(),
            material,
        }
    }

    /// Ground height at a point in the world.
    pub fn height(x: f32, z: f32) -> f32 {
        let broad = value_noise(x / TERRAIN_HILL_WIDTH, z / TERRAIN_HILL_WIDTH);
        let medium = value_noise(
            x / TERRAIN_HILL_WIDTH * 2.7 + 31.4,
            z / TERRAIN_HILL_WIDTH * 2.7,
        );
        let fine = value_noise(
            x / TERRAIN_HILL_WIDTH * 6.1,
            z / TERRAIN_HILL_WIDTH * 6.1 + 12.7,
        );
        (broad * 0.68 + medium * 0.24 + fine * 0.08) * TERRAIN_HILL_HEIGHT
    }

    /// Unit vector pointing straight out of the ground at a point in the world.
    pub fn normal(x: f32, z: f32) -> Vec3 {
        let step = TERRAIN_CELL_SIZE * 0.5;
        let slope_x = Self::height(x + step, z) - Self::height(x - step, z);
        let slope_z = Self::height(x, z + step) - Self::height(x, z - step);
        vec3(-slope_x, 2.0 * step, -slope_z).normalize()
    }

    /// Generates the chunks around `center` and drops the ones left far behind.
    pub fn update(&mut self, center: Vec3) {
        let center_x = (center.x / CHUNK_SIZE).floor() as i32;
        let center_z = (center.z / CHUNK_SIZE).floor() as i32;
        let in_view = |chunk_x: i32, chunk_z: i32, radius: i32| {
            (chunk_x - center_x).pow(2) + (chunk_z - center_z).pow(2) <= radius.pow(2)
        };

        for chunk_x in center_x - TERRAIN_VIEW_CHUNKS..=center_x + TERRAIN_VIEW_CHUNKS {
            for chunk_z in center_z - TERRAIN_VIEW_CHUNKS..=center_z + TERRAIN_VIEW_CHUNKS {
                if in_view(chunk_x, chunk_z, TERRAIN_VIEW_CHUNKS) {
                    self.chunks
                        .entry((chunk_x, chunk_z))
                        .or_insert_with(|| build_chunk(chunk_x, chunk_z));
                }
            }
        }

        // Keep a ring of spare chunks so wobbling across a chunk border doesn't rebuild them.
        self.chunks
            .retain(|&(chunk_x, chunk_z), _| in_view(chunk_x, chunk_z, TERRAIN_VIEW_CHUNKS + 2));
    }

    pub fn draw(&self, camera: &Camera3D) {
        let facing = (camera.target - camera.position).normalize_or_zero();

        self.material.set_uniform("CameraPosition", camera.position);
        self.material.set_uniform(
            "FogRange",
            vec2(VIEW_DISTANCE * 0.4, VIEW_DISTANCE - CHUNK_SIZE),
        );
        self.material
            .set_uniform("FogColor", vec3(SKY_COLOR.r, SKY_COLOR.g, SKY_COLOR.b));
        gl_use_material(&self.material);

        for (&(chunk_x, chunk_z), mesh) in &self.chunks {
            // Skip chunks that are entirely behind the camera.
            let middle = vec3(
                (chunk_x as f32 + 0.5) * CHUNK_SIZE,
                camera.position.y,
                (chunk_z as f32 + 0.5) * CHUNK_SIZE,
            );
            if (middle - camera.position).dot(facing) > -CHUNK_SIZE {
                draw_mesh(mesh);
            }
        }

        gl_use_default_material();
    }
}

/// Builds the mesh for one chunk. Every triangle gets its own three vertices and a single
/// colour, which is what gives the faceted low-poly look.
fn build_chunk(chunk_x: i32, chunk_z: i32) -> Mesh {
    let sun = SUN_DIRECTION.normalize();
    let corner = |cell_x: i32, cell_z: i32| {
        let x = cell_x as f32 * TERRAIN_CELL_SIZE;
        let z = cell_z as f32 * TERRAIN_CELL_SIZE;
        vec3(x, Terrain::height(x, z), z)
    };

    let triangle_count = (TERRAIN_CHUNK_CELLS * TERRAIN_CHUNK_CELLS * 2) as usize;
    let mut vertices = Vec::with_capacity(triangle_count * 3);

    for local_x in 0..TERRAIN_CHUNK_CELLS {
        for local_z in 0..TERRAIN_CHUNK_CELLS {
            let cell_x = chunk_x * TERRAIN_CHUNK_CELLS + local_x;
            let cell_z = chunk_z * TERRAIN_CHUNK_CELLS + local_z;

            let p00 = corner(cell_x, cell_z);
            let p10 = corner(cell_x + 1, cell_z);
            let p01 = corner(cell_x, cell_z + 1);
            let p11 = corner(cell_x + 1, cell_z + 1);

            // Alternate which way each quad is split so the ground doesn't look striped.
            let triangles = if (cell_x + cell_z) % 2 == 0 {
                [[p00, p01, p11], [p00, p11, p10]]
            } else {
                [[p00, p01, p10], [p10, p01, p11]]
            };

            for (index, [a, b, c]) in triangles.into_iter().enumerate() {
                let mut normal = (b - a).cross(c - a).normalize_or_zero();
                if normal.y < 0.0 {
                    normal = -normal;
                }
                let light = AMBIENT_LIGHT + (1.0 - AMBIENT_LIGHT) * normal.dot(sun).max(0.0);

                let altitude = ((a.y + b.y + c.y) / 3.0 / TERRAIN_HILL_HEIGHT).clamp(0.0, 1.0);
                // A little per-triangle variation keeps flat areas from looking like one sheet.
                let tint = 0.94 + 0.12 * hash(cell_x * 2 + index as i32, cell_z);
                let rgb = LOW_COLOR.lerp(HIGH_COLOR, altitude) * light * tint;
                let color = Color::new(rgb.x, rgb.y, rgb.z, 1.0);

                for point in [a, b, c] {
                    vertices.push(Vertex::new2(point, Vec2::ZERO, color));
                }
            }
        }
    }

    Mesh {
        indices: (0..vertices.len() as u16).collect(),
        vertices,
        texture: None,
    }
}

/// Smooth random noise between 0 and 1 that varies about once per unit.
fn value_noise(x: f32, z: f32) -> f32 {
    let cell_x = x.floor();
    let cell_z = z.floor();
    let ease = |t: f32| t * t * (3.0 - 2.0 * t);
    let blend_x = ease(x - cell_x);
    let blend_z = ease(z - cell_z);
    let (cell_x, cell_z) = (cell_x as i32, cell_z as i32);

    let near = hash(cell_x, cell_z) + (hash(cell_x + 1, cell_z) - hash(cell_x, cell_z)) * blend_x;
    let far = hash(cell_x, cell_z + 1)
        + (hash(cell_x + 1, cell_z + 1) - hash(cell_x, cell_z + 1)) * blend_x;
    near + (far - near) * blend_z
}

/// Repeatable random number between 0 and 1 for a pair of integers.
fn hash(x: i32, z: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x85EB_CA6B) ^ (z as u32).wrapping_mul(0xC2B2_AE35);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    (h >> 8) as f32 / (1u32 << 24) as f32
}
