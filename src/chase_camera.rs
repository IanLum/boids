use crate::constants::*;
use crate::player::Player;
use crate::terrain::Terrain;
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};

/// Third-person camera that sits behind the player.
///
/// It keeps its own attitude, which trails the player's. When the player pitches or rolls,
/// the bird visibly swings on screen first and the view catches up a moment later.
///
/// The attitude is stored as three angles so that tilt and roll can each be limited. The
/// limits are applied to what the camera is chasing, not to the camera itself, so it eases
/// up to a limit and away from it again instead of stopping dead.
pub struct ChaseCamera {
    /// Compass direction the camera faces, in radians: 0 is +Z, a quarter turn is +X.
    heading: f32,
    /// Angle of the view above horizontal, in radians.
    tilt: f32,
    /// Bank angle in radians; positive drops the right side.
    roll: f32,
}

/// Limits on how the camera follows the player, in radians.
pub struct CameraLimits {
    /// Furthest the view may point above or below horizontal.
    pub max_tilt: f32,
    /// Furthest the horizon may bank either way.
    pub max_roll: f32,
    /// Fastest the heading, tilt and roll may each change, per second.
    pub max_speed: f32,
}

impl ChaseCamera {
    pub fn new(player: &Player, limits: &CameraLimits) -> Self {
        let (heading, tilt, roll) = target_attitude(player, limits);
        Self {
            heading,
            tilt,
            roll,
        }
    }

    /// `stiffness` is how quickly the camera catches up with the player's turning.
    pub fn update(&mut self, player: &Player, dt: f32, stiffness: f32, limits: &CameraLimits) {
        let (heading, tilt, roll) = target_attitude(player, limits);
        let catch_up = 1.0 - (-stiffness * dt).exp();

        // The steeper the bird climbs or dives, the less its heading means, and going over the
        // top of a loop reverses it outright. Follow the heading less the steeper the bird is,
        // so the camera comes round gradually as the bird does instead of whipping about.
        let steepness = player.forward().y;
        let heading_catch_up = 1.0 - (-stiffness * (1.0 - steepness * steepness) * dt).exp();
        // Turn the short way round towards the target heading.
        let heading_gap = (heading - self.heading + PI).rem_euclid(TAU) - PI;
        let max_step = limits.max_speed * dt;
        let capped = |step: f32| step.clamp(-max_step, max_step);
        self.heading = (self.heading + capped(heading_gap * heading_catch_up)).rem_euclid(TAU);
        self.tilt += capped((tilt - self.tilt) * catch_up);
        self.roll += capped((roll - self.roll) * catch_up);
    }

    /// `distance` is how far behind the player the camera sits.
    pub fn camera(&self, player: &Player, distance: f32) -> Camera3D {
        let along_ground = vec3(self.heading.sin(), 0.0, self.heading.cos());
        let forward = along_ground * self.tilt.cos() + Vec3::Y * self.tilt.sin();
        let level_right = along_ground.cross(Vec3::Y);
        let level_up = level_right.cross(forward);
        let up = level_up * self.roll.cos() + level_right * self.roll.sin();

        // Sitting above the bird, square to the view, puts it in the lower part of the screen.
        let height = CAMERA_HEIGHT * distance / CAMERA_DISTANCE;
        let mut position = player.position - forward * distance + up * height;
        // Don't let the camera dip under the hills when the player skims them.
        let floor = Terrain::height(position.x, position.z) + 1.0;
        position.y = position.y.max(floor);

        Camera3D {
            position,
            target: position + forward,
            up,
            fovy: CAMERA_FOV_DEGREES.to_radians(),
            ..Default::default()
        }
    }
}

/// The heading, tilt and roll the camera should settle on for the player's current attitude,
/// held within `limits`.
fn target_attitude(player: &Player, limits: &CameraLimits) -> (f32, f32, f32) {
    let forward = player.forward();
    let up = player.up();

    // Direction along the ground. Flying straight up or down the nose has none, so use the
    // bird's back instead: it points backwards in a climb and forwards in a dive.
    let mut along_ground = vec3(forward.x, 0.0, forward.z);
    if along_ground.length_squared() < 1e-6 {
        along_ground = vec3(up.x, 0.0, up.z) * -forward.y.signum();
    }
    let along_ground = along_ground.normalize_or(Vec3::Z);
    let heading = along_ground.x.atan2(along_ground.z);

    let pitch = forward.y.clamp(-1.0, 1.0).asin();
    let tilt = (pitch - CAMERA_DIP_DEGREES.to_radians()).clamp(-limits.max_tilt, limits.max_tilt);

    // Bank angle relative to wings-level on this heading.
    let level_right = along_ground.cross(Vec3::Y);
    let level_up = level_right.cross(forward);
    let mut roll = up.dot(level_right).atan2(up.dot(level_up));
    // Past a quarter turn the bird is on its way to upside down. Count that as heading back
    // towards level, so flying inverted settles the camera upright instead of leaving it
    // flipping between hard left and hard right.
    if roll.abs() > PI / 2.0 {
        roll = roll.signum() * (PI - roll.abs());
    }
    let roll = roll.clamp(-limits.max_roll, limits.max_roll);

    (heading, tilt, roll)
}
