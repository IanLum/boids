use macroquad::prelude::*;

// ==== INITIALIZATION PARAMS ====
pub const NUM_BOIDS: usize = 300;
pub const INIT_SPEED: f32 = 5.0;

//
pub const MIN_SPEED: f32 = 8.0;
pub const MAX_SPEED: f32 = 16.0;
pub const ATTRACTION_RANGE: f32 = 6.0;
pub const SEPERATION_RANGE: f32 = ATTRACTION_RANGE / 4.0;

// ==== FORCE PARAMS ====
pub const BORDER_FORCE: f32 = 16.0;
pub const COHESION_FORCE: f32 = 0.8;
pub const SEPERATION_FORCE: f32 = 0.7;
pub const ALIGNMENT_FORCE: f32 = 0.4;

// ==== SIMULATION BOUNDS ====
// Defines an X by Y by Z box centered at the world origin
pub const BOUNDS_X: f32 = 36.0;
pub const BOUNDS_Y: f32 = 20.0;
pub const BOUNDS_Z: f32 = BOUNDS_X;

// ==== BOID MESH SIZE ====
pub const BOID_SIZE: f32 = 0.5;
pub const BOID_LENGTH: f32 = 1.0;
pub const BOID_WIDTH: f32 = 0.8;
pub const BOID_HEIGHT: f32 = 0.3;

// ==== LIGHTING ====
// Direction pointing from the world towards the sun (normalized where it is used)
pub const SUN_DIRECTION: Vec3 = Vec3::new(0.45, 0.8, 0.3);
// Brightness of a face turned fully away from the sun, 0 to 1
pub const AMBIENT_LIGHT: f32 = 0.55;
pub const SKY_COLOR: Color = Color::new(0.62, 0.80, 0.93, 1.0);

// ==== PLAYER FLIGHT ====
pub const PLAYER_SIZE: f32 = 1.6;
pub const PLAYER_COLOR: Color = Color::new(1.0, 0.62, 0.25, 1.0);
// Constant forward speed, in world units per second
pub const FLIGHT_SPEED: f32 = 30.0;
// Fastest roll and pitch, in radians per second, with the key held
pub const ROLL_RATE: f32 = 2.6;
pub const PITCH_RATE: f32 = 1.5;
// How quickly roll and pitch reach their full rate; higher is snappier
pub const CONTROL_RESPONSE: f32 = 6.0;
// Turn rate, in radians per second, when banked a full 90 degrees. Banking turns the bird
// towards the low wing; 0 disables that and leaves turning to roll + pitch alone.
pub const BANK_TURN_RATE: f32 = 0.9;
// Height above the ground the player starts at
pub const START_ALTITUDE: f32 = 25.0;
// Closest the player can get to the ground before skimming off it
pub const GROUND_CLEARANCE: f32 = 0.8;
// How much of the downward motion is returned as upward motion when hitting the ground
pub const GROUND_BOUNCE: f32 = 0.6;

// ==== CHASE CAMERA ====
// How far behind and above the player the camera sits
pub const CAMERA_DISTANCE: f32 = 9.0;
pub const CAMERA_HEIGHT: f32 = 2.6;
// How quickly the camera catches up with the player's turning; lower lags more
pub const CAMERA_STIFFNESS: f32 = 3.5;
pub const CAMERA_FOV_DEGREES: f32 = 60.0;

// ==== TERRAIN ====
// Side length of one ground quad; bigger is chunkier
pub const TERRAIN_CELL_SIZE: f32 = 10.0;
// Quads along one side of a chunk
pub const TERRAIN_CHUNK_CELLS: i32 = 8;
// How many chunks out from the player the ground is drawn
pub const TERRAIN_VIEW_CHUNKS: i32 = 6;
// Height of the tallest hills above the lowest valleys
pub const TERRAIN_HILL_HEIGHT: f32 = 26.0;
// Distance across the broadest hills
pub const TERRAIN_HILL_WIDTH: f32 = 180.0;
