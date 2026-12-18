use macroquad::prelude::*;
// The flock simulation isn't in the sky yet; it comes back once the player can lead it.
#[allow(dead_code)]
mod boid;
mod chase_camera;
#[allow(dead_code)]
mod constants;
mod player;
mod terrain;
mod tuning;

use chase_camera::ChaseCamera;
use constants::*;
use player::Player;
use terrain::Terrain;
use tuning::{Tuning, TuningPanel};

// Longest time a single frame is allowed to advance the game, in seconds. Without it, a long
// gap between frames (e.g. the window sitting in the background) would fling the player away.
const MAX_DT: f32 = 1.0 / 30.0;

fn window_conf() -> Conf {
    Conf {
        window_title: "Boids".to_owned(),
        window_width: 1280,
        window_height: 720,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut terrain = Terrain::new();
    let mut player = Player::new();
    let mut tuning = Tuning::defaults();
    let mut tuning_panel = TuningPanel::default();
    let mut chase_camera = ChaseCamera::new(&player, &tuning.camera_limits());

    loop {
        let dt = get_frame_time().min(MAX_DT);

        if is_key_pressed(KeyCode::R) {
            player = Player::new();
            chase_camera = ChaseCamera::new(&player, &tuning.camera_limits());
        }

        player.update(dt, tuning.level_rate, tuning.max_roll_degrees.to_radians());
        chase_camera.update(
            &player,
            dt,
            tuning.camera_stiffness,
            &tuning.camera_limits(),
        );
        terrain.update(player.position);

        let camera = chase_camera.camera(&player);
        clear_background(SKY_COLOR);
        set_camera(&camera);
        terrain.draw(&camera);
        player.draw();

        set_default_camera();
        tuning_panel.ui(&mut tuning);

        next_frame().await;
    }
}
