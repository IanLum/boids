use crate::constants::*;
use macroquad::prelude::*;
use macroquad::ui::{Ui, hash, root_ui, widgets};
use std::ops::Range;

/// Simulation params that can be tweaked mid run. Defaults come from `constants`.
pub struct Params {
    pub border_force: f32,
    pub cohesion_force: f32,
    pub seperation_force: f32,
    pub alignment_force: f32,
    pub attraction_range: f32,
    pub seperation_range: f32,
    sliders: SliderStates,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            border_force: BORDER_FORCE,
            cohesion_force: COHESION_FORCE,
            seperation_force: SEPERATION_FORCE,
            alignment_force: ALIGNMENT_FORCE,
            attraction_range: ATTRACTION_RANGE,
            seperation_range: SEPERATION_RANGE,
            sliders: SliderStates::default(),
        }
    }
}

impl Params {
    /// Draws the slider panel and applies any changes to `self`. `time_scale` is only displayed.
    pub fn ui(&mut self, time_scale: u32) {
        widgets::Window::new(hash!(), vec2(10.0, 10.0), vec2(400.0, 190.0))
            .label("Params")
            .ui(&mut *root_ui(), |ui| {
                let rows: [(&str, Range<f32>, &mut f32); NUM_SLIDERS] = [
                    ("cohesion", 0.0..4.0, &mut self.cohesion_force),
                    ("seperation", 0.0..4.0, &mut self.seperation_force),
                    ("alignment", 0.0..4.0, &mut self.alignment_force),
                    ("border", 0.0..64.0, &mut self.border_force),
                    ("attract range", 0.0..24.0, &mut self.attraction_range),
                    ("sep range", 0.0..12.0, &mut self.seperation_range),
                ];

                for (index, (label, range, value)) in rows.into_iter().enumerate() {
                    slider(ui, &mut self.sliders, index, label, range, value);
                }

                if ui.button(None, "Reset") {
                    *self = Self::default();
                }
                ui.same_line(0.0);
                ui.label(None, &format!("speed: {time_scale}x  ([ and ] to change)"));
            });
    }
}

const NUM_SLIDERS: usize = 6;

/// UI-only state for the slider panel.
#[derive(Default)]
pub struct SliderStates {
    /// Index of the slider the mouse is currently dragging.
    dragging: Option<usize>,
    /// Contents of each slider's number box.
    texts: [String; NUM_SLIDERS],
    /// The value each number box currently reflects; a mismatch means the text is stale.
    synced: [Option<f32>; NUM_SLIDERS],
}

/// A number box, a slider and a label on one row.
///
/// Unlike macroquad's built-in slider, pressing anywhere on the track jumps the handle to the
/// mouse and starts dragging it.
fn slider(
    ui: &mut Ui,
    states: &mut SliderStates,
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
    widgets::Editbox::new(hash!("param editbox", index), vec2(EDITBOX_WIDTH, HEIGHT))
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
