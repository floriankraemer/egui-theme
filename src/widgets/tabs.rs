//! Browser-style tabs. The selected one is filled like the bar below and flows into it with two
//! concave corners; the others lie flat on the strip.
//!
//! The application places the tabs, so it decides about shrinking, scrolling and dragging them.

use super::{Button, CONTENT_PADDING, focus_ring};
use crate::icons::{self, Icon};
use crate::theme::{self, Colors, mix};
use egui::epaint::Mesh;
use egui::{
    Color32, Context, CornerRadius, Frame, Galley, Margin, Rect, Response, Role, Sense, Shape,
    Stroke, StrokeKind, TextStyle, Ui, Vec2, WidgetInfo, pos2,
};
use std::f32::consts::{FRAC_PI_2, PI};
use std::sync::Arc;

/// Height of the place a tab is shown in. The selected tab fills it, the others are 2 px lower.
pub const TAB_HEIGHT: f32 = 36.0;
/// Narrower than this a title can't be told apart: scroll instead.
pub const TAB_MIN_WIDTH: f32 = 84.0;
pub const TAB_MAX_WIDTH: f32 = 180.0;
/// Width in a strip that scrolls: once it scrolls anyway, titles may as well be readable.
pub const TAB_SCROLL_WIDTH: f32 = 120.0;
/// Radius of the concave corners, which reach this far beside the selected tab.
/// Leave as much room beside the first and last tab of a strip that is clipped.
pub const TAB_CURVE: f32 = 8.0;

const RAISE: f32 = 2.0;
const TOP_RADIUS: u8 = 8;
const LEFT_PADDING: f32 = 12.0;
const RIGHT_PADDING: f32 = 6.0;
const SPACING: f32 = 8.0;
const CLOSE_SIZE: f32 = 20.0;
const CLOSE_ICON: f32 = 16.0;
const CLOSE_RADIUS: u8 = 4;
const DOT: f32 = 8.0;
const LINE: f32 = 2.0;
/// How far above and below a separator ends.
const SEPARATOR_INSET: f32 = 9.0;
/// Over how many points a title that is cut off fades out.
const FADE: f32 = 20.0;
const HOVER_SHARE: f32 = 0.55;
const TOP_MARGIN: i8 = 4;

/// Behind the tabs. On light themes a step darker than the window, so the selected tab stands out.
pub fn tab_strip_fill(ctx: &Context) -> Color32 {
    let c = theme::colors(ctx);
    if ctx.global_style().visuals.dark_mode {
        c.bg
    } else {
        c.hi
    }
}

/// The frame of the panel holding the strip. Show the panel without its separator line,
/// so that the selected tab joins the bar below.
pub fn tab_strip_frame(ctx: &Context) -> Frame {
    Frame::new().fill(tab_strip_fill(ctx)).inner_margin(Margin {
        left: CONTENT_PADDING,
        right: CONTENT_PADDING,
        top: TOP_MARGIN,
        bottom: 0,
    })
}

/// One tab, shown in a place the application gives it.
#[must_use = "show it"]
pub struct Tab<'a> {
    title: &'a str,
    close_name: &'a str,
    close_tooltip: &'a str,
    selected: bool,
    separator: bool,
    dot: Option<Color32>,
    line: Option<Color32>,
}

pub struct TabResponse {
    /// Clicks and drags on the tab, and its context menu.
    pub response: Response,
    /// The close button was clicked.
    pub closed: bool,
    /// The title does not fit: a good moment for a tooltip that says more.
    pub truncated: bool,
}

impl<'a> Tab<'a> {
    /// `close_name` is the accessible name and the tooltip of the close button.
    pub fn new(title: &'a str, close_name: &'a str) -> Self {
        Self {
            title,
            close_name,
            close_tooltip: close_name,
            selected: false,
            separator: false,
            dot: None,
            line: None,
        }
    }

    /// A tooltip for the close button that says more than its name, such as the shortcut.
    pub fn close_tooltip(mut self, tooltip: &'a str) -> Self {
        self.close_tooltip = tooltip;
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// A line at the left edge, for a tab whose left neighbour is another unselected tab.
    pub fn separator(mut self, separator: bool) -> Self {
        self.separator = separator;
        self
    }

    /// A coloured dot before the title.
    pub fn dot(mut self, dot: Option<Color32>) -> Self {
        self.dot = dot;
        self
    }

    /// A coloured line along the bottom, for tabs that belong together.
    pub fn group_line(mut self, line: Option<Color32>) -> Self {
        self.line = line;
        self
    }

    /// The width that shows the whole title, within the limits of a tab.
    pub fn width(&self, ui: &Ui) -> f32 {
        let dot = self.dot.map_or(0.0, |_| DOT + SPACING);
        let title = self.galley(ui, Color32::PLACEHOLDER).size().x.ceil();
        let full = LEFT_PADDING + dot + title + SPACING + CLOSE_SIZE + RIGHT_PADDING;
        full.min(TAB_MAX_WIDTH)
    }

    /// Shows the tab in `rect`, which is [`TAB_HEIGHT`] high and stands on the bottom of the strip.
    pub fn show(
        self,
        ui: &mut Ui,
        rect: Rect,
        id_salt: impl std::hash::Hash + std::fmt::Debug,
    ) -> TabResponse {
        let id = ui.scope_id().with(("tab", id_salt));
        let response = ui.interact(rect, id, Sense::click_and_drag());
        let enabled = ui.is_enabled();
        response
            .widget_info(|| WidgetInfo::selected(Role::Tab, enabled, self.selected, self.title));
        let body = Rect::from_min_max(pos2(rect.left(), rect.top() + RAISE), rect.max);
        let colors = theme::colors(ui.ctx());
        let fill = self.paint_frame(ui, rect, body, &colors);
        let close = Rect::from_center_size(
            pos2(
                rect.right() - RIGHT_PADDING - CLOSE_SIZE / 2.0,
                body.center().y,
            ),
            Vec2::splat(CLOSE_SIZE),
        );
        let truncated = self.paint_title(ui, body, close.left() - SPACING, fill, &colors);
        focus_inside(ui, &response, if self.selected { rect } else { body });
        let closed = self.close_button(ui, close, id.with("close"), &colors);
        TabResponse {
            response,
            closed,
            truncated,
        }
    }

    fn galley(&self, ui: &Ui, color: Color32) -> Arc<Galley> {
        let font = TextStyle::Body.resolve(ui.style());
        ui.painter()
            .layout_no_wrap(self.title.to_owned(), font, color)
    }

    /// Returns what is now behind the title.
    fn paint_frame(&self, ui: &Ui, rect: Rect, body: Rect, colors: &Colors) -> Color32 {
        let strip = tab_strip_fill(ui.ctx());
        let top = CornerRadius {
            nw: TOP_RADIUS,
            ne: TOP_RADIUS,
            sw: 0,
            se: 0,
        };
        let hovered = ui.is_enabled() && ui.rect_contains_pointer(rect);
        let fill = if self.selected {
            ui.painter().rect_filled(rect, top, colors.panel);
            ui.painter().extend(curves(rect, colors.panel));
            colors.panel
        } else if hovered {
            let fill = mix(strip, colors.panel, HOVER_SHARE);
            ui.painter().rect_filled(body, top, fill);
            fill
        } else {
            strip
        };
        if self.separator && !self.selected {
            let y = body.y_range().shrink(SEPARATOR_INSET);
            let x = body.left() + 0.5;
            ui.painter().vline(x, y, Stroke::new(1.0, colors.border));
        }
        if let Some(color) = self.line {
            let line = Rect::from_min_max(pos2(rect.left(), rect.bottom() - LINE), rect.max);
            ui.painter().rect_filled(line, 0, color);
        }
        fill
    }

    /// Dot and title up to `right`; returns whether the title was cut off.
    fn paint_title(&self, ui: &Ui, body: Rect, right: f32, fill: Color32, colors: &Colors) -> bool {
        let mut left = body.left() + LEFT_PADDING;
        if let Some(dot) = self.dot {
            let center = pos2(left + DOT / 2.0, body.center().y);
            ui.painter().circle_filled(center, DOT / 2.0, dot);
            left += DOT + SPACING;
        }
        let color = if self.selected {
            colors.text
        } else {
            colors.dim
        };
        let galley = self.galley(ui, color);
        let area = Rect::from_x_y_ranges(left..=right.max(left), body.y_range());
        let truncated = galley.size().x > area.width() + 0.5;
        let at = pos2(left, body.center().y - galley.size().y / 2.0);
        ui.painter()
            .with_clip_rect(area.intersect(ui.clip_rect()))
            .galley(at, galley, color);
        if truncated {
            let start = (area.right() - FADE).max(area.left());
            let end = Rect::from_x_y_ranges(start..=area.right(), area.y_range().shrink(LINE));
            ui.painter().add(fade(end, fill));
        }
        truncated
    }

    fn close_button(&self, ui: &Ui, rect: Rect, id: egui::Id, colors: &Colors) -> bool {
        let response = ui.interact(rect, id, Sense::click());
        let enabled = ui.is_enabled();
        response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, self.close_name));
        if response.hovered() {
            ui.painter().rect_filled(rect, CLOSE_RADIUS, colors.hi);
        }
        let color = if self.selected {
            colors.text
        } else {
            colors.dim
        };
        let area = Rect::from_center_size(rect.center(), Vec2::splat(CLOSE_ICON));
        icons::image(ui.ctx(), Icon::CANCEL, CLOSE_ICON)
            .tint(color)
            .paint_at(ui, area);
        focus_ring(ui, &response, CLOSE_RADIUS);
        response.on_hover_text(self.close_tooltip).clicked()
    }
}

/// The focus ring lies inside the tab: outside it would be clipped by the strip.
fn focus_inside(ui: &Ui, response: &Response, rect: Rect) {
    if !response.has_focus() {
        return;
    }
    let top = CornerRadius {
        nw: TOP_RADIUS,
        ne: TOP_RADIUS,
        sw: 0,
        se: 0,
    };
    let stroke = Stroke::new(2.0, theme::colors(ui.ctx()).accent);
    ui.painter()
        .rect_stroke(rect, top, stroke, StrokeKind::Inside);
}

/// The two concave corners beside the bottom of the selected tab.
fn curves(tab: Rect, fill: Color32) -> [Shape; 2] {
    let r = TAB_CURVE;
    let y = tab.bottom() - r;
    // Each fan starts 1 px inside the tab, so no seam shows between the two, and goes
    // clockwise, which keeps its first point the one every triangle of the fill starts at.
    let corner = |inside: f32, center: f32, from: f32, to: f32| {
        let steps = 8;
        let arc = (0..=steps).map(|step| {
            let angle = from + (to - from) * step as f32 / steps as f32;
            pos2(center + r * angle.cos(), y + r * angle.sin())
        });
        let mut points = vec![pos2(inside, tab.bottom())];
        if inside < center {
            // Right corner: up the side of the tab, then out and down the arc.
            points.push(pos2(inside, y));
            points.extend(arc);
        } else {
            points.extend(arc);
            points.push(pos2(inside, y));
        }
        Shape::convex_polygon(points, fill, Stroke::NONE)
    };
    [
        corner(tab.left() + 1.0, tab.left() - r, FRAC_PI_2, 0.0),
        corner(tab.right() - 1.0, tab.right() + r, PI, FRAC_PI_2),
    ]
}

/// From nothing on the left to `fill` on the right.
fn fade(rect: Rect, fill: Color32) -> Shape {
    let mut mesh = Mesh::default();
    let clear = Color32::TRANSPARENT;
    mesh.colored_vertex(rect.left_top(), clear);
    mesh.colored_vertex(rect.right_top(), fill);
    mesh.colored_vertex(rect.right_bottom(), fill);
    mesh.colored_vertex(rect.left_bottom(), clear);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    Shape::mesh(mesh)
}

/// The arrows of a strip whose tabs don't fit, at `back` and `forward`, named by `names`.
///
/// Shows nothing while there is nothing to scroll (`max`, the largest offset, is 0), and dims the
/// arrow at whose end `offset` is. Returns -1 or 1 when an arrow was clicked.
pub fn tab_arrows(
    ui: &mut Ui,
    [back, forward]: [Rect; 2],
    names: [&str; 2],
    offset: f32,
    max: f32,
) -> Option<f32> {
    if max <= 0.5 {
        return None;
    }
    let mut arrow = |rect: Rect, icon: Icon, enabled: bool, name: &str| {
        let builder = egui::UiBuilder::new()
            .id_salt(("tab-arrow", name))
            .max_rect(rect);
        let mut child = ui.new_child(builder);
        child
            .add_enabled(enabled, Button::icon_only(icon, name))
            .clicked()
    };
    let back = arrow(back, Icon::CHEVRON_LEFT, offset > 0.5, names[0]);
    let forward = arrow(forward, Icon::CHEVRON_RIGHT, offset < max - 0.5, names[1]);
    match (back, forward) {
        (true, _) => Some(-1.0),
        (_, true) => Some(1.0),
        _ => None,
    }
}
