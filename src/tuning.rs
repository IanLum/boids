use crate::chase_camera::CameraLimits;
use crate::constants::*;
use crate::panel::{Row, Tunable};

/// Flight and camera values that can be tweaked mid run.
pub struct Tuning {
    /// How quickly the bird returns to level flight with no keys held; 0 never levels out.
    pub level_rate: f32,
    /// Furthest the bird may bank either way, in degrees.
    pub max_roll_degrees: f32,
    /// How far behind the bird the camera sits.
    pub camera_distance: f32,
    /// How quickly the camera catches up with the bird's turning; lower lags more.
    pub camera_stiffness: f32,
    /// Fastest the camera may turn, in degrees per second.
    pub camera_max_speed_degrees: f32,
    /// Furthest the camera may look above or below horizontal, in degrees.
    pub camera_max_tilt_degrees: f32,
    /// Furthest the camera may bank with the bird, in degrees.
    pub camera_max_roll_degrees: f32,
}

impl Tuning {
    pub fn camera_limits(&self) -> CameraLimits {
        CameraLimits {
            max_tilt: self.camera_max_tilt_degrees.to_radians(),
            max_roll: self.camera_max_roll_degrees.to_radians(),
            max_speed: self.camera_max_speed_degrees.to_radians(),
        }
    }
}

impl Tunable for Tuning {
    const SAVE_PATH: &'static str = "tuning.cfg";

    fn built_in() -> Self {
        Self {
            level_rate: LEVEL_RATE,
            max_roll_degrees: MAX_ROLL_DEGREES,
            camera_distance: CAMERA_DISTANCE,
            camera_stiffness: CAMERA_STIFFNESS,
            camera_max_speed_degrees: CAMERA_MAX_SPEED_DEGREES,
            camera_max_tilt_degrees: CAMERA_MAX_TILT_DEGREES,
            camera_max_roll_degrees: CAMERA_MAX_ROLL_DEGREES,
        }
    }

    fn rows(&mut self) -> Vec<Row<'_>> {
        vec![
            ("level_rate", "level rate", 0.0..5.0, &mut self.level_rate),
            (
                "max_roll_degrees",
                "max roll",
                0.0..90.0,
                &mut self.max_roll_degrees,
            ),
            (
                "camera_distance",
                "camera distance",
                2.0..60.0,
                &mut self.camera_distance,
            ),
            (
                "camera_stiffness",
                "camera follow",
                0.5..12.0,
                &mut self.camera_stiffness,
            ),
            (
                "camera_max_speed_degrees",
                "camera speed",
                0.0..360.0,
                &mut self.camera_max_speed_degrees,
            ),
            (
                "camera_max_tilt_degrees",
                "camera tilt",
                0.0..90.0,
                &mut self.camera_max_tilt_degrees,
            ),
            (
                "camera_max_roll_degrees",
                "camera roll",
                0.0..90.0,
                &mut self.camera_max_roll_degrees,
            ),
        ]
    }
}
