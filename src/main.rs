use macroquad::prelude::*;
// The flock simulation isn't in the sky yet; it comes back once the player can lead it.
#[allow(dead_code)]
mod boid;
mod chase_camera;
#[allow(dead_code)]
mod constants;
mod player;
mod terrain;

use chase_camera::ChaseCamera;
use constants::*;
use player::Player;
use terrain::Terrain;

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
    let mut chase_camera = ChaseCamera::new(&player);

    loop {
        let dt = get_frame_time().min(MAX_DT);

        if is_key_pressed(KeyCode::R) {
            player = Player::new();
            chase_camera = ChaseCamera::new(&player);
        }

        player.update(dt);
        chase_camera.update(&player, dt);
        terrain.update(player.position);

        let camera = chase_camera.camera(&player);
        clear_background(SKY_COLOR);
        set_camera(&camera);
        terrain.draw(&camera);
        player.draw();

        set_default_camera();
        draw_text(
            "W/S pitch   A/D roll   R reset",
            16.0,
            28.0,
            24.0,
            Color::new(0.1, 0.2, 0.3, 0.8),
        );

        next_frame().await;
    }
}
