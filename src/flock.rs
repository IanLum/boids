use crate::boid::{Boid, Leader};
use crate::constants::*;
use crate::panel::{Row, Tunable};
use crate::terrain::Terrain;
use macroquad::prelude::*;

/// Flocking values that can be tweaked mid run.
///
/// The first six govern how boids react to each other. The `player_` ones are the same
/// rules applied a second time with the player as the only neighbour, so the pull of the
/// player can be set apart from the pull of the flock.
pub struct FlockParams {
    pub cohesion_force: f32,
    pub seperation_force: f32,
    pub alignment_force: f32,
    pub border_force: f32,
    pub attraction_range: f32,
    pub seperation_range: f32,

    pub player_cohesion_force: f32,
    pub player_seperation_force: f32,
    pub player_alignment_force: f32,
    pub player_attraction_range: f32,
    pub player_seperation_range: f32,
}

impl Tunable for FlockParams {
    const SAVE_PATH: &'static str = "flock.cfg";

    fn built_in() -> Self {
        Self {
            cohesion_force: COHESION_FORCE,
            seperation_force: SEPERATION_FORCE,
            alignment_force: ALIGNMENT_FORCE,
            border_force: BORDER_FORCE,
            attraction_range: ATTRACTION_RANGE,
            seperation_range: SEPERATION_RANGE,
            player_cohesion_force: PLAYER_COHESION_FORCE,
            player_seperation_force: PLAYER_SEPERATION_FORCE,
            player_alignment_force: PLAYER_ALIGNMENT_FORCE,
            player_attraction_range: PLAYER_ATTRACTION_RANGE,
            player_seperation_range: PLAYER_SEPERATION_RANGE,
        }
    }

    fn rows(&mut self) -> Vec<Row<'_>> {
        vec![
            (
                "cohesion_force",
                "cohesion",
                0.0..4.0,
                &mut self.cohesion_force,
            ),
            (
                "seperation_force",
                "seperation",
                0.0..20.0,
                &mut self.seperation_force,
            ),
            (
                "alignment_force",
                "alignment",
                0.0..4.0,
                &mut self.alignment_force,
            ),
            ("border_force", "border", 0.0..160.0, &mut self.border_force),
            (
                "attraction_range",
                "attract range",
                0.0..60.0,
                &mut self.attraction_range,
            ),
            (
                "seperation_range",
                "sep range",
                0.0..30.0,
                &mut self.seperation_range,
            ),
            (
                "player_cohesion_force",
                "player cohesion",
                0.0..4.0,
                &mut self.player_cohesion_force,
            ),
            (
                "player_seperation_force",
                "player seperation",
                0.0..20.0,
                &mut self.player_seperation_force,
            ),
            (
                "player_alignment_force",
                "player alignment",
                0.0..8.0,
                &mut self.player_alignment_force,
            ),
            (
                "player_attraction_range",
                "player attract range",
                0.0..120.0,
                &mut self.player_attraction_range,
            ),
            (
                "player_seperation_range",
                "player sep range",
                0.0..30.0,
                &mut self.player_seperation_range,
            ),
        ]
    }
}

/// All the boids sharing the sky with the player.
pub struct Flock {
    boids: Vec<Boid>,
    /// Where every boid was at the start of the step, so each one reacts to the same picture
    /// of the flock regardless of the order they are updated in.
    boids_prior: Vec<Boid>,
}

impl Flock {
    /// Scatters the flock through the flying area around `center`.
    pub fn new(center: Vec3) -> Self {
        let boids = (0..NUM_BOIDS)
            .map(|_| {
                let x = center.x + rand::gen_range(-BOUNDS_X * 0.5, BOUNDS_X * 0.5);
                let z = center.z + rand::gen_range(-BOUNDS_Z * 0.5, BOUNDS_Z * 0.5);
                let y = Terrain::height(x, z) + FLOCK_MIN_ALTITUDE + rand::gen_range(0.0, BOUNDS_Y);
                let heading = vec3(
                    rand::gen_range(-1.0, 1.0),
                    rand::gen_range(-0.3, 0.3),
                    rand::gen_range(-1.0, 1.0),
                );
                Boid::new(
                    vec3(x, y, z),
                    heading.normalize_or(Vec3::Z) * INIT_SPEED,
                    BOID_SIZE,
                    BOID_COLOR,
                )
            })
            .collect();

        Self {
            boids,
            boids_prior: Vec::new(),
        }
    }

    pub fn update(&mut self, leader: &Leader, params: &FlockParams, dt: f32) {
        self.boids_prior.clone_from(&self.boids);
        for boid in &mut self.boids {
            boid.update(&self.boids_prior, leader, params, dt);
        }
    }

    pub fn draw(&self) {
        for boid in &self.boids {
            boid.draw();
        }
    }
}
