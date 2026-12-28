//! Rows for folders, texts, colours and shortcuts.

use super::rows::Row;
use crate::icons::Icon;
use crate::theme::{self, CONTROL_HEIGHT, GAP};
use crate::widgets::{Button, Kind};
use egui::{Align, Align2, Id, Layout, Response, TextEdit, Ui, vec2};
use std::path::Path;

const COLOR_SIZE: [f32; 2] = [48.0, 24.0];

/// The folder is named below the label, so that a long path can wrap. Returns whether the user
/// pressed the button `choose`, which should open the folder dialog of the system.
pub fn folder_row(ui: &mut Ui, label: &str, dir: &Path, choose: &str) -> bool {
    let dir = dir.display().to_string();
    let width = ui.spacing().combo_width;
    let mut clicked = false;
    Row::new(label).help(dir.as_str()).show(ui, width, |ui, _| {
        let button = Button::new(choose).icon(Icon::OPEN_FOLDER);
        clicked = ui.add(button).clicked();
    });
    clicked
}

/// A line of text. Returns whether it changed.
pub fn text_row(ui: &mut Ui, row: Row, text: &mut String) -> bool {
    let width = ui.spacing().combo_width;
    let mut changed = false;
    row.show(ui, width, |ui, name| {
        let width = width.min(ui.available_width());
        changed = text_field(ui, name, text, width).changed();
    });
    changed
}

fn text_field(ui: &mut Ui, name: Id, text: &mut String, width: f32) -> Response {
    let field = TextEdit::singleline(text)
        .desired_width(width)
        .min_size(vec2(width, CONTROL_HEIGHT))
        .align(Align2::LEFT_CENTER);
    ui.add(field).labelled_by(name)
}

/// A colour field that opens a colour picker.
pub fn color_row(ui: &mut Ui, row: Row, color: &mut [u8; 3]) {
    row.show(ui, COLOR_SIZE[0], |ui, name| {
        ui.spacing_mut().interact_size = COLOR_SIZE.into();
        ui.color_edit_button_srgb(color).labelled_by(name);
    });
}

/// What the user did in a [`shortcut_row`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShortcutEdit {
    /// The text changed; it need not be valid.
    Typed,
    /// The text is the default again.
    Reset,
}

/// A shortcut as text, and the button `reset` that brings `default` back. Give `row` the error when
/// the text is not valid or taken: the application keeps the last valid shortcut until it is fixed.
pub fn shortcut_row(
    ui: &mut Ui,
    row: Row,
    text: &mut String,
    default: &str,
    reset: &str,
) -> Option<ShortcutEdit> {
    let wrong = row.error.is_some();
    let width = ui.spacing().combo_width;
    let mut edit = None;
    row.show(ui, width, |ui, name| {
        let size = vec2(width.min(ui.available_width()), CONTROL_HEIGHT);
        let layout = Layout::left_to_right(Align::Center);
        ui.allocate_ui_with_layout(size, layout, |ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            if shortcut_field(ui, name, text, wrong).changed() {
                edit = Some(ShortcutEdit::Typed);
            }
            let reset = Button::icon_only(Icon::REVERT, reset).kind(Kind::Ghost);
            if ui.add_enabled(text != default, reset).clicked() {
                *text = default.to_owned();
                edit = Some(ShortcutEdit::Reset);
            }
        });
    });
    edit
}

fn shortcut_field(ui: &mut Ui, name: Id, text: &mut String, wrong: bool) -> Response {
    let width = ui.available_width() - CONTROL_HEIGHT - GAP;
    ui.scope(|ui| {
        if wrong {
            let tone = theme::colors(ui.ctx()).error;
            ui.visuals_mut().widgets.inactive.bg_stroke.color = tone;
        }
        text_field(ui, name, text, width)
    })
    .inner
}
