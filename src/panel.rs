use macroquad::prelude::*;
use macroquad::ui::{Ui, hash, root_ui, widgets};
use std::ops::Range;

/// One tweakable value: its name in the save file, its label and range in the panel, and
/// the value itself.
pub type Row<'a> = (&'static str, &'static str, Range<f32>, &'a mut f32);

/// A set of values that a `Panel` can show as sliders, reset and save.
pub trait Tunable: Sized {
    /// File the "Save as default" button writes, in the folder the game is run from. When it
    /// exists its values replace the built-in ones as the defaults.
    const SAVE_PATH: &'static str;

    /// The values built into the game, from `constants`.
    fn built_in() -> Self;

    /// Every value, in the order the panel lists them.
    fn rows(&mut self) -> Vec<Row<'_>>;

    /// The defaults: the built-in values, replaced by any that have been saved.
    fn defaults() -> Self {
        let mut values = Self::built_in();
        if let Ok(saved) = std::fs::read_to_string(Self::SAVE_PATH) {
            for line in saved.lines() {
                let Some((name, value)) = line.split_once('=') else {
                    continue;
                };
                let Ok(value) = value.trim().parse::<f32>() else {
                    continue;
                };
                for (row_name, _, range, row_value) in values.rows() {
                    if row_name == name.trim() {
                        *row_value = value.clamp(range.start, range.end);
                    }
                }
            }
        }
        values
    }

    /// Writes the current values to the save file so they become the defaults.
    fn save_as_defaults(&mut self) -> std::io::Result<()> {
        let mut contents = String::new();
        for (name, _, _, value) in self.rows() {
            contents += &format!("{name} = {value}\n");
        }
        std::fs::write(Self::SAVE_PATH, contents)
    }
}

/// An on-screen panel of sliders and buttons for a `Tunable`.
///
/// Its title bar is the handle for everything about the panel itself: drag it to move the
/// panel, click it to collapse the panel down to just the bar or open it again.
pub struct Panel {
    title: &'static str,
    sliders: SliderStates,
    /// Outcome of the last button press, shown beside the buttons.
    status: String,
    collapsed: bool,
    /// Top-left corner of the panel on screen.
    position: Vec2,
    /// Set while the mouse is held down after pressing on the title bar.
    grab: Option<Grab>,
}

/// A press on the title bar that hasn't been released yet.
struct Grab {
    /// Where the mouse went down.
    start: Vec2,
    /// From the panel's corner to where the mouse went down.
    offset: Vec2,
    /// Whether the mouse has moved far enough for this to be a drag and not a click.
    dragged: bool,
}

impl Panel {
    const WIDTH: f32 = 460.0;
    const TITLE_HEIGHT: f32 = 24.0;
    const ROW_HEIGHT: f32 = 21.0;
    /// Height of everything in an open panel other than the slider rows.
    const FIXED_HEIGHT: f32 = 50.0;
    /// How far the mouse can move during a press, in pixels, and still count as a click.
    const CLICK_SLOP: f32 = 4.0;

    /// `title` must be different for every panel. `position` is where the panel's top-left
    /// corner starts out on screen.
    pub fn new(title: &'static str, position: Vec2) -> Self {
        Self {
            title,
            sliders: SliderStates::default(),
            status: String::new(),
            collapsed: false,
            position,
            grab: None,
        }
    }

    /// How tall an open panel with this many sliders is.
    pub fn height_for(row_count: usize) -> f32 {
        Self::FIXED_HEIGHT + Self::ROW_HEIGHT * row_count as f32
    }

    /// Draws the panel and applies any changes to `values`.
    pub fn ui<T: Tunable>(&mut self, values: &mut T) {
        self.handle_title_bar();

        let mut rows = values.rows();
        self.sliders.texts.resize(rows.len(), String::new());
        self.sliders.synced.resize(rows.len(), None);

        let height = if self.collapsed {
            Self::TITLE_HEIGHT
        } else {
            Self::height_for(rows.len())
        };
        let mut reset = false;
        let mut save = false;
        // The title bar is drawn by `draw_title_bar` and handled by `handle_title_bar`, so
        // the window goes without one of its own and is told to stay put.
        widgets::Window::new(hash!(self.title), self.position, vec2(Self::WIDTH, height))
            .titlebar(false)
            .movable(false)
            .ui(&mut *root_ui(), |ui| {
                self.draw_title_bar(ui);
                if self.collapsed {
                    return;
                }

                for (index, (_, label, range, value)) in rows.iter_mut().enumerate() {
                    slider(
                        ui,
                        &mut self.sliders,
                        hash!(self.title, index),
                        index,
                        label,
                        range.clone(),
                        value,
                    );
                }

                reset = ui.button(None, "Reset");
                ui.same_line(0.0);
                save = ui.button(None, "Save as default");
                ui.same_line(0.0);
                ui.label(None, &self.status);
            });
        drop(rows);

        if reset {
            *values = T::defaults();
            self.status = "reset to defaults".to_owned();
        }
        if save {
            self.status = match values.save_as_defaults() {
                Ok(()) => format!("saved to {}", T::SAVE_PATH),
                Err(error) => format!("couldn't save: {error}"),
            };
        }
    }

    /// Moves the panel while its title bar is dragged, and toggles `collapsed` when the bar
    /// is clicked without dragging.
    fn handle_title_bar(&mut self) {
        let mouse = Vec2::from(mouse_position());
        let title_bar = Rect::new(
            self.position.x,
            self.position.y,
            Self::WIDTH,
            Self::TITLE_HEIGHT,
        );
        if is_mouse_button_pressed(MouseButton::Left) && title_bar.contains(mouse) {
            self.grab = Some(Grab {
                start: mouse,
                offset: mouse - self.position,
                dragged: false,
            });
        }

        let Some(grab) = &mut self.grab else {
            return;
        };
        if mouse.distance(grab.start) > Self::CLICK_SLOP {
            grab.dragged = true;
        }
        if grab.dragged {
            self.position = mouse - grab.offset;
        }
        if !is_mouse_button_down(MouseButton::Left) {
            if !grab.dragged {
                self.collapsed = !self.collapsed;
            }
            self.grab = None;
        }
    }

    /// Draws the title bar as the first row of the panel: a small triangle, pointing down
    /// while the panel is open and right while it is collapsed, then the panel's name.
    fn draw_title_bar(&self, ui: &mut Ui) {
        const ARROW_HALF_SIZE: i32 = 5;
        const ARROW_COLOR: Color = Color::new(0.25, 0.25, 0.25, 1.0);

        let mut canvas = ui.canvas();
        let corner = canvas.request_space(vec2(0.0, Self::TITLE_HEIGHT - 6.0));
        let center = corner + vec2(8.0, Self::TITLE_HEIGHT * 0.5 - 4.0);
        // Built from one-pixel lines, each shorter than the last, narrowing to the point.
        for step in 0..=ARROW_HALF_SIZE {
            let along = (step - ARROW_HALF_SIZE / 2) as f32;
            let half_width = (ARROW_HALF_SIZE - step) as f32;
            let (from, to) = if self.collapsed {
                (vec2(along, -half_width), vec2(along, half_width))
            } else {
                (vec2(-half_width, along), vec2(half_width, along))
            };
            canvas.line(center + from, center + to, ARROW_COLOR);
        }

        ui.same_line(22.0);
        ui.label(None, self.title);
    }
}

/// UI-only state for a panel's sliders, one entry per slider.
#[derive(Default)]
struct SliderStates {
    /// Index of the slider the mouse is currently dragging.
    dragging: Option<usize>,
    /// Contents of each slider's number box.
    texts: Vec<String>,
    /// The value each number box currently reflects; a mismatch means the text is stale.
    synced: Vec<Option<f32>>,
}

/// A number box, a slider and a label on one row.
///
/// Unlike macroquad's built-in slider, pressing anywhere on the track jumps the handle to the
/// mouse and starts dragging it. `id` must be different for every slider on screen.
fn slider(
    ui: &mut Ui,
    states: &mut SliderStates,
    id: u64,
    index: usize,
    label: &str,
    range: Range<f32>,
    value: &mut f32,
) {
    const HEIGHT: f32 = 19.0;
    const EDITBOX_WIDTH: f32 = 50.0;
    const TRACK_WIDTH: f32 = 220.0;
    const HANDLE_WIDTH: f32 = 8.0;
    const GAP: f32 = 5.0;

    let pos = ui
        .canvas()
        .request_space(vec2(EDITBOX_WIDTH + GAP + TRACK_WIDTH + GAP, HEIGHT));

    // Number box: typing a value sets the param, anything else changing the param rewrites it.
    let text = &mut states.texts[index];
    if states.synced[index] != Some(*value) {
        *text = format!("{:.2}", *value);
        states.synced[index] = Some(*value);
    }
    let old_text = text.clone();
    widgets::Editbox::new(id, vec2(EDITBOX_WIDTH, HEIGHT))
        .position(pos)
        .multiline(false)
        .filter(&|character| character.is_ascii_digit() || character == '.')
        .ui(ui, text);
    if *text != old_text
        && let Ok(typed) = text.parse::<f32>()
    {
        *value = typed.clamp(range.start, range.end);
        states.synced[index] = Some(*value);
    }

    // Track: a press anywhere on it grabs the handle, which then follows the mouse until release.
    let track_x = pos.x + EDITBOX_WIDTH + GAP;
    let track_rect = Rect::new(
        track_x - HANDLE_WIDTH * 0.5,
        pos.y,
        TRACK_WIDTH + HANDLE_WIDTH,
        HEIGHT,
    );
    ui.canvas().rect(track_rect, None, None);
    if ui.last_item_clicked() {
        states.dragging = Some(index);
    }
    let dragging = states.dragging == Some(index);
    if dragging {
        if is_mouse_button_down(MouseButton::Left) {
            let t = ((mouse_position().0 - track_x) / TRACK_WIDTH).clamp(0.0, 1.0);
            *value = range.start + (range.end - range.start) * t;
        } else {
            states.dragging = None;
        }
    }

    let t = ((*value - range.start) / (range.end - range.start)).clamp(0.0, 1.0);
    let handle_x = track_x + t * TRACK_WIDTH;
    let mid_y = pos.y + HEIGHT * 0.5;
    let mut canvas = ui.canvas();
    canvas.line(
        vec2(track_x, mid_y),
        vec2(track_x + TRACK_WIDTH, mid_y),
        DARKGRAY,
    );
    canvas.rect(
        Rect::new(handle_x - HANDLE_WIDTH * 0.5, pos.y, HANDLE_WIDTH, HEIGHT),
        None,
        if dragging { DARKGRAY } else { GRAY },
    );

    ui.same_line(0.0);
    ui.label(None, label);
}
