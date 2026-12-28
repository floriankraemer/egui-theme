//! The bars above and below the content.

use super::CONTENT_PADDING;
use crate::theme::{self, CONTROL_HEIGHT};
use egui::{Color32, Frame, Margin, Sense, Ui, vec2};

/// The frame of a bar; `fill` is normally the `panel` colour.
pub fn bar_frame(fill: Color32) -> Frame {
    Frame::NONE
        .fill(fill)
        .inner_margin(Margin::same(CONTENT_PADDING))
}

/// A short vertical line between two groups of buttons in a bar.
pub fn bar_separator(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(1.0, CONTROL_HEIGHT), Sense::hover());
    let colour = theme::colors(ui.ctx()).border;
    ui.painter()
        .rect_filled(rect.shrink2(vec2(0.0, 6.0)), 0, colour);
}
