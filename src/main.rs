use macroquad::prelude::*;
mod boid;
mod constants;
mod params;

use boid::Boid;
use constants::*;
use params::Params;

fn window_conf() -> Conf {
    Conf {
        window_title: "Boids".to_owned(),
        window_width: 1280,
        window_height: 720,
        ..Default::default()
    }
}

fn init_boids() -> Vec<Boid> {
    (0..NUM_BOIDS)
        .map(|_| {
            Boid::new(
                vec3(
                    rand::gen_range(-BOUNDS_X * 0.5, BOUNDS_X * 0.5),
                    rand::gen_range(-BOUNDS_Y * 0.5, BOUNDS_Y * 0.5),
                    rand::gen_range(-BOUNDS_Z * 0.5, BOUNDS_Z * 0.5),
                ),
                vec3(
                    rand::gen_range(-1.0, 1.0),
                    rand::gen_range(-1.0, 1.0),
                    rand::gen_range(-1.0, 1.0),
                )
                .normalize()
                    * INIT_SPEED,
                BOID_SIZE,
                SKYBLUE,
            )
        })
        .collect()
}

fn draw_world() {
    clear_background(Color::from_rgba(16, 24, 32, 255));
    // draw_grid_ex(
    //     40,
    //     1.0,
    //     GRAY,
    //     DARKGRAY,
    //     vec3(0.0, -BOUNDS_Y * 0.5, 0.0),
    //     Quat::IDENTITY,
    // );
    // // Visual reference center.
    // draw_cube_wires(
    //     vec3(0.0, 0.0, 0.0),
    //     vec3(BOUNDS_X, BOUNDS_Y, BOUNDS_Z),
    //     LIGHTGRAY,
    // );
}

#[macroquad::main(window_conf)]
async fn main() {
    let camera = Camera3D {
        position: vec3(30.0, -8.0, 0.0),
        target: vec3(0.0, 0.0, 0.0),
        up: vec3(0.0, 1.0, 0.0),
        ..Default::default()
    };

    let mut boids = init_boids();
    let mut boids_prior: Vec<Boid> = vec![];

    let mut params = Params::default();

    let mut sim_time = 0.0;
    // Number of sim steps run per frame: 1 is real time, 2 is double speed, and so on.
    let mut time_scale: u32 = 1;

    loop {
        // Cap the step so a long gap between frames (e.g. the window sitting in the
        // background) pauses the sim instead of flinging every boid across the world.
        let dt = get_frame_time().min(MAX_DT);

        if is_key_pressed(KeyCode::R) {
            boids = init_boids();
        }
        if is_key_pressed(KeyCode::LeftBracket) {
            time_scale = (time_scale - 1).max(1);
        }
        if is_key_pressed(KeyCode::RightBracket) {
            time_scale = (time_scale + 1).min(MAX_TIME_SCALE);
        }

        set_camera(&camera);

        draw_world();

        // Speed up by running more steps per frame rather than taking bigger steps, so the
        // sim behaves the same at every speed.
        for _ in 0..time_scale {
            boids_prior.clone_from(&boids);
            for boid in &mut boids {
                boid.update(&boids_prior, &params, dt);
            }
            sim_time += dt;
        }
        for boid in &boids {
            boid.draw();
        }

        set_default_camera();
        params.ui(time_scale);

        next_frame().await;
    }
}
