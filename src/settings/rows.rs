//! The boxed rows a settings page is built from. They work in any other panel of options too.

use crate::icons::{self, Icon};
use crate::theme::{self, BOX_RADIUS};
use crate::widgets::{ValueSlider, setting_row, toggle};
use egui::emath::Numeric;
use egui::style::WidgetVisuals;
use egui::{ComboBox, Frame, Id, Label, Margin, Rect, Response, RichText, Stroke, Ui, vec2};

const FIELD_WIDTH: f32 = 248.0;
const SLIDER_WIDTH: f32 = 140.0;
const ROW_PADDING: f32 = 10.0;
const BOX_PADDING: i8 = 12;
const GROUP_GAP: f32 = 8.0;
const SUB_INDENT: f32 = 16.0;
const SWITCH_WIDTH: f32 = 36.0;
const NOTE_ICON: f32 = 16.0;

/// The control sizes of an option page: fields and lists, and the track of a slider. The settings
/// window sets them itself; a narrower panel sets its own `combo_width` and `slider_width`.
pub fn page_metrics(ui: &mut Ui) {
    let spacing = ui.spacing_mut();
    spacing.combo_width = FIELD_WIDTH;
    spacing.slider_width = SLIDER_WIDTH;
}

/// A heading with its rows in one box below it.
pub fn group(ui: &mut Ui, title: &str, rows: impl FnOnce(&mut Ui)) {
    ui.add(Label::new(RichText::new(title).strong()).wrap());
    let colors = theme::colors(ui.ctx());
    Frame::new()
        .fill(colors.panel)
        .stroke(Stroke::new(1.0, colors.border))
        .corner_radius(BOX_RADIUS)
        .inner_margin(Margin::symmetric(BOX_PADDING, 0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.0;
            rows(ui);
        });
    ui.add_space(GROUP_GAP);
}

/// One entry of a box, separated from the one above it.
pub fn line(ui: &mut Ui, contents: impl FnOnce(&mut Ui)) {
    if ui.min_rect().height() > 0.5 {
        let stroke = Stroke::new(1.0, theme::colors(ui.ctx()).separator);
        let top = ui.cursor().top();
        ui.painter().hline(ui.max_rect().x_range(), top, stroke);
    }
    ui.add_space(ROW_PADDING);
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 4.0;
        contents(ui);
    });
    ui.add_space(ROW_PADDING);
}

/// The name of a setting with what belongs to it; [`Row::show`] adds its control.
#[must_use = "show it"]
pub struct Row<'a> {
    label: &'a str,
    help: Option<&'a str>,
    pub(super) error: Option<&'a str>,
    icon: Option<Icon>,
    enabled: bool,
    sub: bool,
}

impl<'a> Row<'a> {
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            help: None,
            error: None,
            icon: None,
            enabled: true,
            sub: false,
        }
    }

    pub fn help(mut self, help: impl Into<Option<&'a str>>) -> Self {
        self.help = help.into();
        self
    }

    /// Why the value of the control is not accepted.
    pub fn error(mut self, error: Option<&'a str>) -> Self {
        self.error = error;
        self
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// A disabled row stays in place, with its name dimmed.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Belongs to the row above it.
    pub fn sub(mut self) -> Self {
        self.sub = true;
        self
    }

    /// `width` is what the control needs. `control` gets the id of the name, to be `labelled_by` it.
    pub fn show(self, ui: &mut Ui, width: f32, control: impl FnOnce(&mut Ui, Id)) {
        line(ui, |ui| {
            ui.horizontal_top(|ui| {
                self.lead(ui);
                ui.vertical(|ui| self.body(ui, width, control));
            });
            if let Some(error) = self.error {
                let tone = theme::colors(ui.ctx()).error_text;
                note_text(ui, Icon::ERROR, tone, RichText::new(error).color(tone));
            }
        });
    }

    fn lead(&self, ui: &mut Ui) {
        if self.sub {
            ui.add_space(SUB_INDENT);
        }
        if let Some(icon) = self.icon {
            let tint = theme::colors(ui.ctx()).text;
            ui.add(icons::image(ui.ctx(), icon, NOTE_ICON).tint(tint));
        }
    }

    fn body(&self, ui: &mut Ui, width: f32, control: impl FnOnce(&mut Ui, Id)) {
        if !self.enabled {
            let dim = theme::colors(ui.ctx()).dim;
            ui.visuals_mut().override_text_color = Some(dim);
        }
        let enabled = self.enabled;
        setting_row(ui, self.label, self.help, width, |ui, name| {
            ui.add_enabled_ui(enabled, |ui| control(ui, name));
        });
    }
}

/// A switch.
pub fn toggle_row(ui: &mut Ui, row: Row, on: &mut bool) {
    let name = row.label;
    row.show(ui, SWITCH_WIDTH, |ui, _| {
        toggle(ui, on, name);
    });
}

/// A slider with its value.
pub fn slider_row<N: Numeric>(ui: &mut Ui, row: Row, slider: ValueSlider<'_, N>) {
    let width = slider.size(ui).x;
    row.show(ui, width, |ui, _| {
        ui.add(slider);
    });
}

/// A drop-down list. `id` must be unique in the window.
pub fn choice_row<T: Copy + PartialEq>(
    ui: &mut Ui,
    row: Row,
    id: &'static str,
    value: &mut T,
    options: &[(T, String)],
) {
    let width = ui.spacing().combo_width;
    row.show(ui, width, |ui, name| {
        choice(ui, id, value, options).labelled_by(name);
    });
}

fn choice<T: Copy + PartialEq>(
    ui: &mut Ui,
    id: &'static str,
    value: &mut T,
    options: &[(T, String)],
) -> Response {
    let shown = options
        .iter()
        .find(|(candidate, _)| candidate == value)
        .map_or("", |(_, text)| text.as_str());
    let width = ui.spacing().combo_width.min(ui.available_width());
    ComboBox::from_id_salt(id)
        .icon(chevron)
        .selected_text(shown)
        .width(width)
        .truncate()
        .show_ui(ui, |ui| {
            for (candidate, text) in options {
                ui.selectable_value(value, *candidate, text.as_str());
            }
        })
        .response
}

/// The arrow of a list, from the same icon set as every other one.
fn chevron(ui: &Ui, rect: Rect, visuals: &WidgetVisuals, _open: bool) {
    let side = rect.width().max(rect.height());
    let at = Rect::from_center_size(rect.center(), vec2(side, side));
    icons::image(ui.ctx(), Icon::CHEVRON_DOWN, side)
        .tint(visuals.fg_stroke.color)
        .paint_at(ui, at);
}

/// An explanation that belongs to the rows around it.
pub fn info(ui: &mut Ui, text: &str) {
    let dim = theme::colors(ui.ctx()).dim;
    let text = RichText::new(text).small().color(dim);
    line(ui, |ui| note_text(ui, Icon::INFO, dim, text));
}

/// Like [`info`] for a risk the user should know about.
pub fn warning(ui: &mut Ui, text: &str) {
    let tone = theme::colors(ui.ctx()).warning;
    let text = RichText::new(text).small();
    line(ui, |ui| note_text(ui, Icon::WARNING, tone, text));
}

fn note_text(ui: &mut Ui, icon: Icon, tone: egui::Color32, text: RichText) {
    ui.horizontal_top(|ui| {
        let size = vec2(NOTE_ICON, NOTE_ICON);
        ui.add_sized(size, icons::image(ui.ctx(), icon, NOTE_ICON).tint(tone));
        ui.add(Label::new(text).wrap());
    });
}
