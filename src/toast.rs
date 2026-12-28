//! Messages about what just happened, shown over the window. One of them can offer an action.

use crate::icons::{self, Icon};
use crate::theme::{self, CONTROL_HEIGHT, GAP};
use crate::widgets::{Button, CONTENT_PADDING};
use egui::{Align2, Area, Context, Frame, Id, Label, Margin, Order, Sense, Ui, vec2};

const INFO_SECS: f64 = 4.0;
const ERROR_SECS: f64 = 8.0;
const MAX_WIDTH: f32 = 420.0;
const ICON_PT: f32 = 20.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Info,
    Error,
}

/// `T` is what the application gets back when the user presses the button of the toast.
#[derive(Clone, Debug, PartialEq)]
pub struct Toast<T> {
    level: Level,
    text: String,
    action: Option<Action<T>>,
}

#[derive(Clone, Debug, PartialEq)]
struct Action<T> {
    icon: Icon,
    label: String,
    value: T,
}

impl<T> Toast<T> {
    pub fn new(level: Level, text: impl Into<String>) -> Self {
        Self {
            level,
            text: text.into(),
            action: None,
        }
    }

    /// A button below the text, such as "Open folder".
    pub fn action(mut self, icon: Icon, label: impl Into<String>, value: T) -> Self {
        self.action = Some(Action {
            icon,
            label: label.into(),
            value,
        });
        self
    }

    fn lifetime(&self) -> f64 {
        match self.level {
            Level::Info => INFO_SECS,
            Level::Error => ERROR_SECS,
        }
    }
}

/// The toasts of one window. Information disappears after 4 seconds, an error after 8.
#[derive(Debug)]
pub struct Toasts<T> {
    /// Each with the time it disappears at.
    items: Vec<(Toast<T>, f64)>,
}

impl<T> Default for Toasts<T> {
    fn default() -> Self {
        Self { items: Vec::new() }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Choice {
    Dismiss,
    Act,
}

impl<T> Toasts<T> {
    /// `now` is the time of egui's input.
    pub fn push(&mut self, toast: Toast<T>, now: f64) {
        let until = now + toast.lifetime();
        self.items.push((toast, until));
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    fn prune(&mut self, now: f64) {
        self.items.retain(|(_, until)| *until > now);
    }

    /// Draws the toasts in the lower right corner, `lift` above the bottom edge. `dismiss` names the
    /// close button. Returns the value of the action the user chose.
    pub fn show(&mut self, ctx: &Context, lift: f32, dismiss: &str) -> Option<T> {
        let now = ctx.input(|input| input.time);
        self.prune(now);
        let next_expiry = self.items.iter().map(|(_, until)| *until);
        let next_expiry = next_expiry.reduce(f64::min)?;
        ctx.request_repaint_after_secs((next_expiry - now).max(0.0) as f32);
        let margin = f32::from(CONTENT_PADDING);
        let width = MAX_WIDTH.min(ctx.content_rect().width() - 2.0 * margin);
        let mut chosen = None;
        Area::new(Id::unique("egui-theme-toasts"))
            .order(Order::Tooltip)
            .anchor(Align2::RIGHT_BOTTOM, vec2(-margin, -margin - lift))
            .show(ctx, |ui| {
                let shown = self.items.iter().enumerate();
                chosen = shown
                    .filter_map(|(i, (toast, _))| Some((i, show_one(ui, toast, width, dismiss)?)))
                    .last();
            });
        let (index, choice) = chosen?;
        let (toast, _) = self.items.remove(index);
        let action = toast.action.filter(|_| choice == Choice::Act)?;
        Some(action.value)
    }
}

fn show_one<T>(ui: &mut Ui, toast: &Toast<T>, width: f32, dismiss: &str) -> Option<Choice> {
    let frame = Frame::popup(ui.style()).inner_margin(Margin::same(CONTENT_PADDING));
    let text_width =
        width - 2.0 * f32::from(CONTENT_PADDING) - ICON_PT - CONTROL_HEIGHT - 2.0 * GAP;
    let content = |ui: &mut Ui| {
        let dismissed = ui
            .horizontal(|ui| {
                level_icon(ui, toast.level);
                ui.vertical(|ui| {
                    ui.set_max_width(text_width);
                    ui.add(Label::new(&toast.text).wrap());
                });
                ui.add(Button::icon_only(Icon::CANCEL, dismiss)).clicked()
            })
            .inner;
        if dismissed {
            return Some(Choice::Dismiss);
        }
        action_button(ui, toast.action.as_ref()?)
    };
    frame.show(ui, content).inner
}

fn action_button<T>(ui: &mut Ui, action: &Action<T>) -> Option<Choice> {
    let button = Button::new(&action.label).icon(action.icon);
    let clicked = ui
        .horizontal(|ui| {
            ui.add_space(ICON_PT + GAP);
            ui.add(button).clicked()
        })
        .inner;
    clicked.then_some(Choice::Act)
}

fn level_icon(ui: &mut Ui, level: Level) {
    let colors = theme::colors(ui.ctx());
    let (icon, colour) = match level {
        Level::Info => (Icon::SUCCESS, colors.accent_text),
        Level::Error => (Icon::ERROR, colors.error_text),
    };
    let (rect, _) = ui.allocate_exact_size(vec2(ICON_PT, ICON_PT), Sense::hover());
    icons::image(ui.ctx(), icon, ICON_PT)
        .tint(colour)
        .paint_at(ui, rect);
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;

    fn saved(level: Level) -> Toast<u8> {
        Toast::new(level, "Saved to shot.png")
    }

    fn with_folder(level: Level) -> Toast<u8> {
        saved(level).action(Icon::OPEN_FOLDER, "Open folder", 7)
    }

    /// Shows `toast`, presses `button` and returns what came back and whether the toast is gone.
    fn press(toast: Toast<u8>, button: &str) -> (Option<u8>, bool) {
        let mut toasts = Toasts::default();
        toasts.push(toast, 0.0);
        let mut chosen = None;
        let mut harness = Harness::builder().build_ui(|ui| {
            chosen = chosen.take().or(toasts.show(ui.ctx(), 0.0, "Dismiss"));
        });
        harness.run();
        harness.get_by_label(button).click();
        harness.run();
        drop(harness);
        (chosen, toasts.is_empty())
    }

    #[test]
    fn errors_stay_longer_than_information() {
        let mut toasts = Toasts::default();
        toasts.push(saved(Level::Info), 0.0);
        toasts.push(saved(Level::Error), 0.0);
        toasts.prune(INFO_SECS + 0.1);
        assert_eq!(toasts.items.len(), 1);
        assert_eq!(toasts.items[0].0.level, Level::Error);
        toasts.prune(ERROR_SECS + 0.1);
        assert!(toasts.is_empty());
    }

    #[test]
    fn the_action_hands_back_its_value_and_removes_the_toast() {
        assert_eq!(
            press(with_folder(Level::Info), "Open folder"),
            (Some(7), true)
        );
    }

    #[test]
    fn a_toast_can_be_dismissed() {
        assert_eq!(press(with_folder(Level::Error), "Dismiss"), (None, true));
    }

    #[test]
    fn a_toast_without_an_action_shows_only_its_text() {
        let mut toasts = Toasts::default();
        toasts.push(saved(Level::Error), 0.0);
        let harness = Harness::builder().build_ui(|ui| {
            toasts.show(ui.ctx(), 0.0, "Dismiss");
        });
        assert!(harness.query_by_label("Saved to shot.png").is_some());
        assert!(harness.query_by_label("Open folder").is_none());
    }
}
