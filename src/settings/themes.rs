//! The themes to pick from, each shown in its own colours.

use crate::icons::{self, Icon};
use crate::theme::{
    self, BOX_RADIUS, Colors, DEFAULT_THEME, GAP, LIGHT_THEME, Palette, SYSTEM, Theme,
};
use egui::{
    Align2, CornerRadius, Rect, Response, Role, Sense, Stroke, StrokeKind, TextStyle, Ui,
    WidgetInfo, pos2, vec2,
};

const MIN_WIDTH: f32 = 132.0;
const HEIGHT: f32 = 76.0;
const INSET: f32 = 4.0;
const PREVIEW_HEIGHT: f32 = 44.0;
const CHECK_PT: f32 = 16.0;

/// A theme the user can pick.
#[derive(Clone, Debug)]
pub struct ThemeChoice {
    /// What is stored.
    pub id: String,
    pub name: String,
    /// The palettes shown side by side on the tile.
    pub previews: Vec<Palette>,
}

impl ThemeChoice {
    pub fn of(theme: &Theme) -> Self {
        Self {
            id: theme.id.clone(),
            name: theme.name.clone(),
            previews: vec![theme.palette],
        }
    }

    /// Follows the light or dark mode of the operating system, and shows both of its themes.
    pub fn system(name: impl Into<String>) -> Self {
        let palettes = [DEFAULT_THEME, LIGHT_THEME].map(|id| theme::find(id).palette);
        Self {
            id: SYSTEM.to_owned(),
            name: name.into(),
            previews: palettes.to_vec(),
        }
    }

    /// Following the system, then every built-in theme. Only the first three have names to translate;
    /// the others are proper names.
    pub fn built_in(system: &str, dark: &str, light: &str) -> Vec<Self> {
        let named = |theme: &Theme| {
            let mut choice = Self::of(theme);
            match theme.id.as_str() {
                DEFAULT_THEME => choice.name = dark.to_owned(),
                LIGHT_THEME => choice.name = light.to_owned(),
                _ => {}
            }
            choice
        };
        let themes = theme::all().iter().map(named);
        std::iter::once(Self::system(system))
            .chain(themes)
            .collect()
    }
}

/// Stores the id of the picked theme. A stored id that no choice has shows as [`DEFAULT_THEME`],
/// which is also what [`theme::find`] falls back to.
pub fn theme_tiles(ui: &mut Ui, choices: &[ThemeChoice], stored: &mut String) {
    let known = choices.iter().any(|choice| choice.id == *stored);
    let selected = if known {
        stored.clone()
    } else {
        DEFAULT_THEME.to_owned()
    };
    ui.spacing_mut().item_spacing = vec2(GAP, GAP);
    let columns = ((ui.available_width() + GAP) / (MIN_WIDTH + GAP)).max(1.0) as usize;
    let width = (ui.available_width() - GAP * (columns - 1) as f32) / columns as f32;
    for row in choices.chunks(columns) {
        ui.horizontal(|ui| {
            if let Some(picked) = tile_row(ui, row, width, &selected) {
                stored.clone_from(&picked.id);
            }
        });
    }
}

fn tile_row<'a>(
    ui: &mut Ui,
    choices: &'a [ThemeChoice],
    width: f32,
    selected: &str,
) -> Option<&'a ThemeChoice> {
    let mut picked = None;
    for choice in choices {
        if tile(ui, choice, width, choice.id == selected).clicked() {
            picked = Some(choice);
        }
    }
    picked
}

fn tile(ui: &mut Ui, choice: &ThemeChoice, width: f32, selected: bool) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(width, HEIGHT), Sense::click());
    let name = choice.name.as_str();
    response.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, selected, name));
    if ui.is_rect_visible(rect) {
        let colors = theme::colors(ui.ctx());
        outline(ui, &colors, &response, selected);
        let preview = Rect::from_min_size(
            rect.min + vec2(INSET, INSET),
            vec2(width - 2.0 * INSET, PREVIEW_HEIGHT),
        );
        samples(ui, &choice.previews, preview);
        caption(ui, name, preview, selected);
    }
    response.on_hover_text(name)
}

fn outline(ui: &Ui, colors: &Colors, response: &Response, selected: bool) {
    let (width, tone) = match (selected, response.hovered() || response.has_focus()) {
        (true, _) => (2.0, colors.accent),
        (false, true) => (1.0, colors.control),
        (false, false) => (1.0, colors.border),
    };
    let radius = CornerRadius::same(BOX_RADIUS);
    let stroke = Stroke::new(width, tone);
    ui.painter()
        .rect_stroke(response.rect, radius, stroke, StrokeKind::Inside);
}

fn samples(ui: &Ui, palettes: &[Palette], area: Rect) {
    let width = area.width() / palettes.len().max(1) as f32;
    for (index, palette) in palettes.iter().enumerate() {
        let left = area.left() + index as f32 * width;
        let part = Rect::from_min_size(pos2(left, area.top()), vec2(width, area.height()));
        sample(ui, palette, part);
    }
}

/// Two lines of text and an accent button, as a miniature of a panel.
fn sample(ui: &Ui, palette: &Palette, area: Rect) {
    let painter = ui.painter();
    painter.rect_filled(area, CornerRadius::same(5), palette.panel);
    let room = area.shrink(8.0);
    let bars = [
        (0.0, room.width() * 0.8, 4.0, palette.text),
        (8.0, room.width() * 0.55, 4.0, palette.dim),
        (16.0, room.width().min(24.0), 8.0, palette.accent),
    ];
    for (top, width, height, color) in bars {
        let at = pos2(room.left(), room.top() + top + 2.0);
        let bar = Rect::from_min_size(at, vec2(width, height));
        painter.rect_filled(bar, CornerRadius::same(2), color);
    }
}

/// The name below the preview, with a check mark in front when picked.
fn caption(ui: &Ui, name: &str, preview: Rect, selected: bool) {
    let colors = theme::colors(ui.ctx());
    let line = Rect::from_min_size(
        pos2(preview.left() + INSET, preview.bottom() + INSET),
        vec2(preview.width() - INSET, 20.0),
    );
    let mut left = line.left();
    if selected {
        let at = pos2(left, line.center().y - CHECK_PT / 2.0);
        icons::image(ui.ctx(), Icon::APPLY, CHECK_PT)
            .tint(colors.text)
            .paint_at(ui, Rect::from_min_size(at, vec2(CHECK_PT, CHECK_PT)));
        left += CHECK_PT + INSET;
    }
    let font = TextStyle::Small.resolve(ui.style());
    ui.painter().with_clip_rect(line).text(
        pos2(left, line.center().y),
        Align2::LEFT_CENTER,
        name,
        font,
        colors.text,
    );
}
