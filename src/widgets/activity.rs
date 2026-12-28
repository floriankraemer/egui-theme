//! The only two things that move by themselves: something is busy, or something is live.

use crate::icons::{self, Icon};
use crate::theme;
use egui::{Color32, Sense, Ui, Vec2};
use std::f32::consts::TAU;
use std::time::Duration;

/// How often the animations are redrawn, while they are on screen.
const FRAME: Duration = Duration::from_millis(33);
const SPIN_SECS: f64 = 1.0;
const PULSE_SECS: f64 = 1.6;
const PULSE_LOW: f32 = 0.35;
const DOT_SIZE: f32 = 12.0;

/// A turning circle for work of unknown length. Say in words beside it what is happening.
pub fn busy(ui: &mut Ui, size: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let angle = cycle(ui, SPIN_SECS) * TAU;
    icons::image(ui.ctx(), Icon::LOADING, size)
        .tint(theme::colors(ui.ctx()).text)
        .rotate(angle, Vec2::splat(0.5))
        .paint_at(ui, rect);
}

/// The dot of something live, such as a running recording.
pub fn pulsing_dot(ui: &mut Ui, tone: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(DOT_SIZE), Sense::hover());
    let swing = (cycle(ui, PULSE_SECS) * TAU).cos() / 2.0 + 0.5;
    let alpha = PULSE_LOW + (1.0 - PULSE_LOW) * swing;
    let tone = tone.gamma_multiply(alpha);
    ui.painter()
        .circle_filled(rect.center(), DOT_SIZE / 2.0, tone);
}

/// Where in a cycle of `secs` an animation is, from 0 to 1. Asks for the next frame only while there
/// is one to see.
fn cycle(ui: &Ui, secs: f64) -> f32 {
    let (time, minimized) = ui.input(|i| (i.time, i.viewport().minimized == Some(true)));
    if ui.is_sizing_pass() || minimized {
        return 0.0;
    }
    ui.ctx().request_repaint_after(FRAME);
    (time / secs).fract() as f32
}
