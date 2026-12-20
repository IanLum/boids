use macroquad::prelude::*;

// ==== FLOCK ====
// The flock shares the sky with the player, so its speeds and distances are sized to match
// the player's bird and flight speed. The forces and ranges below are the starting values of
// the in-game sliders.
pub const NUM_BOIDS: usize = 300;
pub const INIT_SPEED: f32 = FLIGHT_SPEED;
pub const MIN_SPEED: f32 = 22.0;
pub const MAX_SPEED: f32 = 38.0;
pub const ATTRACTION_RANGE: f32 = 15.0;
pub const SEPERATION_RANGE: f32 = ATTRACTION_RANGE / 4.0;

// ==== FORCE PARAMS ====
pub const BORDER_FORCE: f32 = 40.0;
pub const COHESION_FORCE: f32 = 0.8;
pub const SEPERATION_FORCE: f32 = 4.5;
pub const ALIGNMENT_FORCE: f32 = 0.4;

// ==== PLAYER AS A BOID ====
// The same rules again, applied to the player alone. Alignment is the strong one: boids near
// the player turn to fly the way the player is flying.
pub const PLAYER_COHESION_FORCE: f32 = 0.4;
pub const PLAYER_SEPERATION_FORCE: f32 = 9.0;
pub const PLAYER_ALIGNMENT_FORCE: f32 = 2.0;
pub const PLAYER_ATTRACTION_RANGE: f32 = 40.0;
pub const PLAYER_SEPERATION_RANGE: f32 = 6.0;

// ==== FLYING AREA ====
// The flock is kept inside an X by Y by Z box that follows the player across the world
pub const BOUNDS_X: f32 = 160.0;
pub const BOUNDS_Y: f32 = 50.0;
pub const BOUNDS_Z: f32 = BOUNDS_X;
// Height of the bottom of that box above the ground
pub const FLOCK_MIN_ALTITUDE: f32 = 6.0;

// ==== BOID MESH ====
pub const BOID_SIZE: f32 = PLAYER_SIZE;
pub const BOID_COLOR: Color = Color::new(0.14, 0.14, 0.14, 1.0);
pub const BOID_LENGTH: f32 = 1.0;
pub const BOID_WIDTH: f32 = 0.8;
pub const BOID_HEIGHT: f32 = 0.3;

// ==== LIGHTING ====
// Direction pointing from the world towards the sun (normalized where it is used)
pub const SUN_DIRECTION: Vec3 = Vec3::new(0.45, 0.8, 0.3);
// Brightness of a face turned fully away from the sun, 0 to 1
pub const AMBIENT_LIGHT: f32 = 0.55;
pub const SKY_COLOR: Color = Color::new(0.80, 0.80, 0.80, 1.0);

// ==== PLAYER FLIGHT ====
pub const PLAYER_SIZE: f32 = 1.6;
pub const PLAYER_COLOR: Color = Color::new(0.97, 0.97, 0.97, 1.0);
// Constant forward speed, in world units per second
pub const FLIGHT_SPEED: f32 = 30.0;
// Fastest roll and pitch, in radians per second, with the key held
pub const ROLL_RATE: f32 = 2.6;
pub const PITCH_RATE: f32 = 1.5;
// Furthest the bird may bank either way, in degrees. This is the starting value of the
// in-game slider.
pub const MAX_ROLL_DEGREES: f32 = 60.0;
// Rolling slows down over this many radians before reaching the bank limit
pub const ROLL_LIMIT_SOFTNESS: f32 = 0.3;
// How quickly roll and pitch reach their full rate; higher is snappier
pub const CONTROL_RESPONSE: f32 = 6.0;
// Turn rate, in radians per second, when banked a full 90 degrees. Banking turns the bird
// towards the low wing; 0 disables that and leaves turning to roll + pitch alone.
pub const BANK_TURN_RATE: f32 = 0.9;
// How quickly the bird returns to level flight when no keys are held; higher is faster and 0
// never levels out. This is the starting value of the in-game slider.
pub const LEVEL_RATE: f32 = 1.5;
// Height above the ground the player starts at
pub const START_ALTITUDE: f32 = 25.0;
// Closest the player can get to the ground before skimming off it
pub const GROUND_CLEARANCE: f32 = 0.8;
// How much of the downward motion is returned as upward motion when hitting the ground
pub const GROUND_BOUNCE: f32 = 0.6;

// ==== CHASE CAMERA ====
// How far behind and above the player the camera sits, measured along and square to the
// direction it is looking. The distance is the starting value of the in-game slider; the
// height grows and shrinks with it so the bird stays in the same place on screen.
pub const CAMERA_DISTANCE: f32 = 12.3;
pub const CAMERA_HEIGHT: f32 = 1.7;
// How far below the bird's own pitch the camera looks, in degrees, so that more ground than
// sky is in view during level flight
pub const CAMERA_DIP_DEGREES: f32 = 8.0;
// How quickly the camera catches up with the player's turning; lower lags more. This is the
// starting value of the in-game slider.
pub const CAMERA_STIFFNESS: f32 = 3.5;
pub const CAMERA_FOV_DEGREES: f32 = 60.0;
// Fastest the camera may turn, in degrees per second. This is the starting value of the
// in-game slider.
pub const CAMERA_MAX_SPEED_DEGREES: f32 = 120.0;
// Furthest the camera may look above or below horizontal, in degrees. This is the starting
// value of the in-game slider.
pub const CAMERA_MAX_TILT_DEGREES: f32 = 20.0;
// Furthest the camera may bank with the bird, in degrees; 0 keeps the horizon level. This is
// the starting value of the in-game slider.
pub const CAMERA_MAX_ROLL_DEGREES: f32 = 20.0;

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
