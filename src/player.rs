use crate::boid::draw_wedge;
use crate::constants::*;
use crate::terrain::Terrain;
use macroquad::prelude::*;

/// The bird the player flies. It always moves forward at `FLIGHT_SPEED`; the player only
/// steers by rolling and pitching.
pub struct Player {
    pub position: Vec3,
    /// Rotates the resting pose (nose along +Z, back along +Y) into the current attitude.
    pub orientation: Quat,
    /// Current roll and pitch speeds, eased towards what the keys ask for.
    roll_rate: f32,
    pitch_rate: f32,
}

impl Player {
    pub fn new() -> Self {
        Self {
            position: vec3(0.0, Terrain::height(0.0, 0.0) + START_ALTITUDE, 0.0),
            orientation: Quat::IDENTITY,
            roll_rate: 0.0,
            pitch_rate: 0.0,
        }
    }

    pub fn forward(&self) -> Vec3 {
        self.orientation * Vec3::Z
    }

    pub fn up(&self) -> Vec3 {
        self.orientation * Vec3::Y
    }

    pub fn right(&self) -> Vec3 {
        self.forward().cross(self.up())
    }

    pub fn update(&mut self, dt: f32) {
        // D rolls right, A rolls left. S pulls the nose up, W pushes it down.
        let roll_input = key_axis(KeyCode::D, KeyCode::A);
        let pitch_input = key_axis(KeyCode::S, KeyCode::W);

        let ease = 1.0 - (-CONTROL_RESPONSE * dt).exp();
        self.roll_rate += (roll_input * ROLL_RATE - self.roll_rate) * ease;
        self.pitch_rate += (pitch_input * PITCH_RATE - self.pitch_rate) * ease;

        // The lower a wing dips, the faster the bird turns towards it.
        let turn_rate = BANK_TURN_RATE * self.right().y;

        let turn = Quat::from_axis_angle(Vec3::Y, turn_rate * dt);
        let roll = Quat::from_axis_angle(self.forward(), self.roll_rate * dt);
        let pitch = Quat::from_axis_angle(self.right(), self.pitch_rate * dt);
        self.orientation = (turn * roll * pitch * self.orientation).normalize();

        self.position += self.forward() * FLIGHT_SPEED * dt;
        self.skim_ground();
    }

    /// Keeps the bird above the ground, deflecting its heading off the slope if it flew into it.
    fn skim_ground(&mut self) {
        let floor = Terrain::height(self.position.x, self.position.z) + GROUND_CLEARANCE;
        if self.position.y >= floor {
            return;
        }
        self.position.y = floor;

        let forward = self.forward();
        let normal = Terrain::normal(self.position.x, self.position.z);
        let into_ground = forward.dot(normal);
        if into_ground < 0.0 {
            let deflected = (forward - normal * into_ground * (1.0 + GROUND_BOUNCE)).normalize();
            self.orientation =
                (Quat::from_rotation_arc(forward, deflected) * self.orientation).normalize();
        }
    }

    pub fn draw(&self) {
        draw_wedge(
            self.position,
            self.forward(),
            self.right(),
            self.up(),
            PLAYER_SIZE,
            PLAYER_COLOR,
        );
    }
}

/// 1 while only `positive` is held, -1 while only `negative` is, otherwise 0.
fn key_axis(positive: KeyCode, negative: KeyCode) -> f32 {
    (is_key_down(positive) as i32 - is_key_down(negative) as i32) as f32
}
