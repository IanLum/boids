use macroquad::prelude::*;
mod boid;
mod chase_camera;
mod constants;
mod flock;
mod panel;
mod player;
mod terrain;
mod tuning;

use boid::Leader;
use chase_camera::ChaseCamera;
use constants::*;
use flock::{Flock, FlockParams};
use panel::{Panel, Tunable};
use player::Player;
use terrain::Terrain;
use tuning::Tuning;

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
    let mut tuning_panel = Panel::new("Tuning", vec2(10.0, 10.0));
    let mut flock = Flock::new(player.position);
    let mut flock_params = FlockParams::defaults();
    // Starts just below the tuning panel.
    let mut flock_panel = Panel::new("Flock", vec2(10.0, 20.0 + Panel::height_for(7)));
    let mut chase_camera = ChaseCamera::new(&player, &tuning.camera_limits());

    loop {
        let dt = get_frame_time().min(MAX_DT);

        if is_key_pressed(KeyCode::R) {
            player = Player::new();
            flock = Flock::new(player.position);
            chase_camera = ChaseCamera::new(&player, &tuning.camera_limits());
        }

        player.update(dt, tuning.level_rate, tuning.max_roll_degrees.to_radians());
        chase_camera.update(
            &player,
            dt,
            tuning.camera_stiffness,
            &tuning.camera_limits(),
        );
        let leader = Leader {
            position: player.position,
            velocity: player.velocity(),
        };
        flock.update(&leader, &flock_params, dt);
        terrain.update(player.position);

        let camera = chase_camera.camera(&player, tuning.camera_distance);
        clear_background(SKY_COLOR);
        set_camera(&camera);
        terrain.draw(&camera);
        flock.draw();
        player.draw();

        set_default_camera();
        tuning_panel.ui(&mut tuning);
        flock_panel.ui(&mut flock_params);

        next_frame().await;
    }
}
