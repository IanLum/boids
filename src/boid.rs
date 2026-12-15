use crate::constants::*;
use macroquad::prelude::*;
#[derive(Clone)]
pub struct Boid {
    position: Vec3,
    velocity: Vec3,
    size: f32,
    color: Color,
}

impl Boid {
    pub fn new(position: Vec3, velocity: Vec3, size: f32, color: Color) -> Self {
        Self {
            position,
            velocity,
            size,
            color,
        }
    }

    pub fn update(&mut self, boids: &[Boid], dt: f32) {
        let cohesion = self.cohesion(&boids) * dt;
        let seperation = self.seperation(&boids) * dt;
        let alignment = self.alignment(&boids) * dt;

        self.velocity += cohesion;
        self.velocity += seperation;
        self.velocity += alignment;
        self.velocity += self.avoid_borders() * dt;
        self.clamp_speed();

        // println!(
        //     "cohesion: {:<10.2} seperation: {:<10.2} alignment: {:<10.2} velocity: {:<10.2}",
        //     cohesion.length(),
        //     seperation.length(),
        //     alignment.length(),
        //     self.velocity.length()
        // );

        self.position += self.velocity * dt;
    }

    pub fn draw(&self) {
        let (local_forward, local_right, local_up) = self.local_coordinates();

        draw_wedge(
            self.position,
            local_forward,
            local_right,
            local_up,
            self.size,
            self.color,
        );
    }

    fn clamp_speed(&mut self) {
        if self.velocity.length_squared() > MAX_SPEED.powi(2) {
            self.velocity = self.velocity.normalize() * MAX_SPEED;
        }
        if self.velocity.length_squared() < MIN_SPEED.powi(2) {
            self.velocity = self.velocity.normalize() * MIN_SPEED;
        }
    }

    fn is_self(&self, other: &Boid) -> bool {
        self.position.distance_squared(other.position) < 1e-6
    }

    fn cohesion(&self, boids: &[Boid]) -> Vec3 {
        let mut center = Vec3::ZERO;
        let mut num_neighbors = 0;

        for other in boids {
            if self.is_self(other) {
                continue;
            }
            if (other.position - self.position).length_squared() < ATTRACTION_RANGE.powi(2) {
                center += other.position;
                num_neighbors += 1;
            }
        }

        if num_neighbors > 0 {
            center /= num_neighbors as f32;
            return (center - self.position) * COHESION_FORCE;
        }

        return Vec3::ZERO;
    }

    fn seperation(&self, boids: &[Boid]) -> Vec3 {
        let mut force = Vec3::ZERO;

        for other in boids {
            if self.is_self(other) {
                continue;
            }

            let diff = self.position - other.position;
            let dist_sq = diff.length_squared();

            if dist_sq < SEPERATION_RANGE.powi(2) && dist_sq > 0.0001 {
                force += diff / dist_sq; // inverse-square: stronger when closer
            }
        }
        force * SEPERATION_FORCE
    }

    fn alignment(&self, boids: &[Boid]) -> Vec3 {
        let mut avg_velocity = Vec3::ZERO;
        let mut num_neighbors = 0;

        for other in boids {
            if self.is_self(other) {
                continue;
            }
            if (self.position - other.position).length_squared() < ATTRACTION_RANGE.powi(2) {
                avg_velocity += other.velocity;
                num_neighbors += 1;
            }
        }
        if num_neighbors > 0 {
            avg_velocity /= num_neighbors as f32;
            return (avg_velocity - self.velocity) * ALIGNMENT_FORCE;
        }

        return Vec3::ZERO;
    }

    fn avoid_borders(&self) -> Vec3 {
        let mut force = Vec3::ZERO;
        if self.position.x < -BOUNDS_X * 0.5 {
            force.x += BORDER_FORCE;
        } else if self.position.x > BOUNDS_X * 0.5 {
            force.x -= BORDER_FORCE;
        }
        if self.position.y < -BOUNDS_Y * 0.5 {
            force.y += BORDER_FORCE;
        } else if self.position.y > BOUNDS_Y * 0.5 {
            force.y -= BORDER_FORCE;
        }
        if self.position.z < -BOUNDS_Z * 0.5 {
            force.z += BORDER_FORCE;
        } else if self.position.z > BOUNDS_Z * 0.5 {
            force.z -= BORDER_FORCE;
        }
        return force;
    }

    fn local_coordinates(&self) -> (Vec3, Vec3, Vec3) {
        let local_forward = if self.velocity.length_squared() < 0.0001 {
            vec3(0.0, 0.0, 1.0)
        } else {
            self.velocity.normalize()
        };
        let world_up = vec3(0.0, 1.0, 0.0);
        let mut local_right = local_forward.cross(world_up);

        if local_right.length_squared() < 0.0001 {
            local_right = vec3(1.0, 0.0, 0.0);
        } else {
            local_right = local_right.normalize();
        }

        let mut local_up = local_right.cross(local_forward);
        if local_up.length_squared() < 0.0001 {
            local_up = world_up;
        } else {
            local_up = local_up.normalize();
        }

        (local_forward, local_right, local_up)
    }
}

/// Draws the wedge-shaped bird mesh at `position`, oriented by the given local axes.
///
/// Each face is flat shaded against the sun so the shape reads in 3D.
pub fn draw_wedge(position: Vec3, forward: Vec3, right: Vec3, up: Vec3, size: f32, color: Color) {
    let back = -forward * BOID_LENGTH * 0.5;
    let tip = position + forward * BOID_LENGTH * 0.5 * size;
    let left = position + (back - right * BOID_WIDTH * 0.5) * size;
    let right = position + (back + right * BOID_WIDTH * 0.5) * size;
    let top = position + (back + up * BOID_HEIGHT * 0.5) * size;
    let bottom = position + (back - up * BOID_HEIGHT * 0.5) * size;

    let faces = [
        [tip, top, left],
        [tip, left, bottom],
        [tip, bottom, right],
        [tip, right, top],
        [top, bottom, left],
        [top, right, bottom],
    ];

    let sun = SUN_DIRECTION.normalize();
    let mut vertices = Vec::with_capacity(faces.len() * 3);
    for [a, b, c] in faces {
        // Point the normal away from the middle of the mesh, whatever the winding.
        let mut normal = (b - a).cross(c - a).normalize_or_zero();
        if normal.dot((a + b + c) / 3.0 - position) < 0.0 {
            normal = -normal;
        }
        let light = AMBIENT_LIGHT + (1.0 - AMBIENT_LIGHT) * normal.dot(sun).max(0.0);
        let shaded = Color::new(color.r * light, color.g * light, color.b * light, color.a);
        for corner in [a, b, c] {
            vertices.push(Vertex::new2(corner, Vec2::ZERO, shaded));
        }
    }

    draw_mesh(&Mesh {
        indices: (0..vertices.len() as u16).collect(),
        vertices,
        texture: None,
    });
}
