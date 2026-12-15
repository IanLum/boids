use crate::constants::*;
use crate::player::Player;
use crate::terrain::Terrain;
use macroquad::prelude::*;

/// Third-person camera that sits behind the player.
///
/// It keeps its own orientation, which trails the player's. When the player pitches or
/// rolls, the bird visibly swings on screen first and the view catches up a moment later.
pub struct ChaseCamera {
    orientation: Quat,
}

impl ChaseCamera {
    pub fn new(player: &Player) -> Self {
        Self {
            orientation: player.orientation,
        }
    }

    pub fn update(&mut self, player: &Player, dt: f32) {
        let catch_up = 1.0 - (-CAMERA_STIFFNESS * dt).exp();
        self.orientation = self
            .orientation
            .slerp(player.orientation, catch_up)
            .normalize();
    }

    pub fn camera(&self, player: &Player) -> Camera3D {
        let forward = self.orientation * Vec3::Z;
        let up = self.orientation * Vec3::Y;

        let mut position = player.position - forward * CAMERA_DISTANCE + up * CAMERA_HEIGHT;
        // Don't let the camera dip under the hills when the player skims them.
        let floor = Terrain::height(position.x, position.z) + 1.0;
        position.y = position.y.max(floor);

        Camera3D {
            position,
            // Aim a little ahead of the bird so it sits in the lower part of the view.
            target: player.position + forward * CAMERA_DISTANCE,
            up,
            fovy: CAMERA_FOV_DEGREES.to_radians(),
            ..Default::default()
        }
    }
}
