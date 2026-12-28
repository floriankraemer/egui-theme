//! The start screen: one question and a row of cards that each do one thing at once.

use super::{CONTENT_PADDING, SECTION_GAP, corner_brackets, focus_ring, kbd};
use crate::theme::{self, BOX_RADIUS, Colors, GAP, SMALL_TEXT_SIZE, TEXT_SIZE};
use egui::{
    Align, Color32, CornerRadius, FontId, Galley, Layout, Rect, Response, Role, Sense, Stroke,
    StrokeKind, Ui, UiBuilder, WidgetInfo, pos2, text::LayoutJob, vec2,
};
use std::sync::Arc;

const MAX_ROW_WIDTH: f32 = 1080.0;
const WIDE_ROW: f32 = 960.0;
const WIDE_GAP: f32 = 12.0;
const PICTURE_WIDTH: f32 = 140.0;
/// The height of the picture on a card, as a part of its width.
pub const PICTURE_RATIO: f32 = 72.0 / 140.0;
const TITLE_SIZE: f32 = 20.0;
const KEYS_HEIGHT: f32 = 20.0;
const LINE_GAP: f32 = 4.0;
const PADDING: f32 = CONTENT_PADDING as f32;

/// One way to start.
#[derive(Clone, Debug)]
pub struct Card<'a> {
    pub name: &'a str,
    /// One line about the effect; of a disabled card, why it is not available.
    pub help: &'a str,
    /// The shortcuts that do the same.
    pub keys: Vec<String>,
    /// The one used last, marked with corner brackets.
    pub last: bool,
    pub enabled: bool,
}

pub struct StartScreen<'a> {
    pub title: &'a str,
    pub cards: &'a [Card<'a>],
    /// The colour of the brackets: `accent`, or `error` where a click records.
    pub tone: Color32,
    /// The height of what the application adds below the cards, or 0.
    pub below: f32,
}

/// Draws the title and the cards in the middle of the free space and returns the card clicked.
/// `picture` draws the picture of the card with that index, as wide as it is told and
/// [`PICTURE_RATIO`] times that high. The cursor ends where the content below the cards starts.
pub fn start_screen(
    ui: &mut Ui,
    screen: &StartScreen<'_>,
    mut picture: impl FnMut(&mut Ui, usize, f32),
) -> Option<usize> {
    let row = Row::fit(ui, screen.cards);
    let area = ui.available_rect_before_wrap();
    let colors = theme::colors(ui.ctx());
    let inner = area.width() - 2.0 * PADDING;
    let title = centred(ui, screen.title, TITLE_SIZE, colors.text, inner);
    let below = if screen.below > 0.0 {
        SECTION_GAP + screen.below
    } else {
        0.0
    };
    let total = title.size().y + SECTION_GAP + row.height + below;
    ui.add_space(((area.height() - total) / 2.0).max(PADDING));
    heading(ui, screen.title, title, &colors);
    let gap = SECTION_GAP - ui.spacing().item_spacing.y;
    ui.add_space(gap);
    let (strip, _) = ui.allocate_exact_size(vec2(area.width(), row.height), Sense::hover());
    let mut clicked = None;
    for (index, (card, texts)) in screen.cards.iter().zip(&row.texts).enumerate() {
        let rect = row.place(strip, index);
        let response = frame(ui, rect, index, card, screen.tone);
        content(ui, rect, card, texts, |ui, width| picture(ui, index, width));
        if response.clicked() {
            clicked = Some(index);
        }
        if !card.enabled {
            response.on_hover_text(card.help);
        }
    }
    if below > 0.0 {
        ui.add_space(gap);
    }
    clicked
}

fn heading(ui: &mut Ui, text: &str, galley: Arc<Galley>, colors: &Colors) {
    let size = vec2(ui.available_width(), galley.size().y);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(Role::Heading, true, text));
    ui.painter()
        .galley(pos2(rect.center().x, rect.top()), galley, colors.text);
}

/// The measures the cards share: all are as wide as each other and as high as the tallest.
struct Row {
    texts: Vec<Texts>,
    width: f32,
    height: f32,
    gap: f32,
}

struct Texts {
    name: Arc<Galley>,
    help: Arc<Galley>,
}

impl Row {
    fn fit(ui: &Ui, cards: &[Card<'_>]) -> Self {
        let available = ui.available_width();
        let count = cards.len().max(1) as f32;
        let gap = if available >= WIDE_ROW { WIDE_GAP } else { GAP };
        let row = (available - 2.0 * PADDING).min(MAX_ROW_WIDTH);
        let width = ((row - gap * (count - 1.0)) / count).floor();
        let inner = width - 2.0 * PADDING;
        let texts: Vec<_> = cards.iter().map(|c| Texts::of(ui, c, inner)).collect();
        let height = texts.iter().map(|t| t.height(inner)).fold(0.0, f32::max);
        Self {
            texts,
            width,
            height,
            gap,
        }
    }

    fn place(&self, strip: Rect, index: usize) -> Rect {
        let count = self.texts.len() as f32;
        let used = self.width * count + self.gap * (count - 1.0);
        let left = strip.center().x - used / 2.0 + index as f32 * (self.width + self.gap);
        Rect::from_min_size(pos2(left, strip.top()), vec2(self.width, self.height))
    }
}

impl Texts {
    fn of(ui: &Ui, card: &Card<'_>, width: f32) -> Self {
        let colors = theme::colors(ui.ctx());
        Self {
            name: centred(ui, card.name, TEXT_SIZE, colors.text, width),
            help: centred(ui, card.help, SMALL_TEXT_SIZE, colors.dim, width),
        }
    }

    fn height(&self, inner: f32) -> f32 {
        let picture = inner.min(PICTURE_WIDTH) * PICTURE_RATIO;
        let texts = self.name.size().y + LINE_GAP + self.help.size().y;
        picture + 3.0 * LINE_GAP + texts + GAP + KEYS_HEIGHT + 2.0 * PADDING
    }
}

fn centred(ui: &Ui, text: &str, size: f32, color: Color32, width: f32) -> Arc<Galley> {
    let wrapped = |width: f32| {
        let font = FontId::proportional(size);
        let mut job = LayoutJob::simple(text.to_owned(), font, color, width);
        job.halign = Align::Center;
        ui.painter().layout_job(job)
    };
    let full = wrapped(width);
    // Text without spaces, such as Japanese, breaks anywhere and would leave one character alone.
    if full.rows.len() < 2 || text.contains(' ') {
        return full;
    }
    wrapped(narrowest(width, |w| {
        wrapped(w).rows.len() <= full.rows.len()
    }))
}

/// The smallest width up to `width` that still `fits`, to the point.
fn narrowest(width: f32, fits: impl Fn(f32) -> bool) -> f32 {
    let (mut low, mut high) = (0.0, width);
    while high - low > 1.0 {
        let middle = (low + high) / 2.0;
        if fits(middle) {
            high = middle;
        } else {
            low = middle;
        }
    }
    high
}

fn frame(ui: &Ui, rect: Rect, index: usize, card: &Card<'_>, tone: Color32) -> Response {
    let sense = if card.enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let response = ui.interact(rect, ui.scope_id().with(("card", index)), sense);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, card.enabled, card.name));
    let colors = theme::colors(ui.ctx());
    let lit = card.enabled && response.hovered() || response.has_focus();
    let (fill, edge) = if lit {
        (colors.hi, colors.control)
    } else {
        (colors.panel, colors.border)
    };
    let radius = CornerRadius::same(BOX_RADIUS);
    let stroke = Stroke::new(1.0, edge);
    ui.painter()
        .rect(rect, radius, fill, stroke, StrokeKind::Inside);
    focus_ring(ui, &response, BOX_RADIUS);
    if card.last {
        corner_brackets(ui.painter(), rect, tone, 16.0, 8.0);
    }
    response
}

fn content(
    ui: &mut Ui,
    rect: Rect,
    card: &Card<'_>,
    texts: &Texts,
    picture: impl FnOnce(&mut Ui, f32),
) {
    let colors = theme::colors(ui.ctx());
    let inner = rect.shrink(PADDING);
    let layout = Layout::top_down(Align::Center);
    let mut child = ui.new_child(UiBuilder::new().max_rect(inner).layout(layout));
    if !card.enabled {
        child.disable();
    }
    let width = inner.width().min(PICTURE_WIDTH);
    picture(&mut child, width);
    let mut y = inner.top() + width * PICTURE_RATIO + 3.0 * LINE_GAP;
    for (galley, color) in [(&texts.name, colors.text), (&texts.help, colors.dim)] {
        let at = pos2(inner.center().x, y);
        child.painter().galley(at, galley.clone(), color);
        y += galley.size().y + LINE_GAP;
    }
    keys(&mut child, inner, &card.keys);
}

fn keys(ui: &mut Ui, inner: Rect, keys: &[String]) {
    let font = FontId::proportional(SMALL_TEXT_SIZE);
    let chip = |key: &String| {
        let text = ui
            .painter()
            .layout_no_wrap(key.clone(), font.clone(), Color32::WHITE);
        text.size().x + 12.0
    };
    let gaps = LINE_GAP * keys.len().saturating_sub(1) as f32;
    let width = keys.iter().map(chip).sum::<f32>() + gaps;
    let row = Rect::from_min_size(
        pos2(inner.center().x - width / 2.0, inner.bottom() - KEYS_HEIGHT),
        vec2(width, KEYS_HEIGHT),
    );
    let layout = Layout::left_to_right(Align::Center);
    let mut row = ui.new_child(UiBuilder::new().max_rect(row).layout(layout));
    row.spacing_mut().item_spacing.x = LINE_GAP;
    for key in keys {
        kbd(&mut row, key);
    }
}
