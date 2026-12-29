//! The settings window: a search and a list of pages on the left, grouped rows on the right.
//!
//! The application describes its pages and groups in a [`Catalog`] and draws the rows of each group
//! with [`rows`], [`fields`] and [`theme_tiles`]. [`SettingsView`] does the rest: navigation, search,
//! headings, scrolling and the keyboard. There is no OK button: compare the settings before and
//! after [`SettingsView::show`], and apply and store them when they differ.

pub mod fields;
pub mod rows;
mod sidebar;
mod themes;

pub use themes::{ThemeChoice, theme_tiles};

use crate::icons::Icon;
use crate::theme;
use crate::widgets::CONTENT_PADDING;
use egui::{
    CentralPanel, Frame, Key, Margin, Modifiers, Panel, Popup, RichText, ScrollArea, Ui,
    ViewportBuilder,
};

pub const WINDOW_SIZE: [f32; 2] = [960.0, 640.0];
pub const MIN_WINDOW_SIZE: [f32; 2] = [600.0, 420.0];

const SIDEBAR_WIDTH: f32 = 216.0;
/// How wide the content of a page gets in a large window.
pub const PAGE_WIDTH: f32 = 760.0;
const TITLE_GAP: f32 = 4.0;
/// Room kept free on the right of a page for the scroll bar.
const SCROLL_BAR_ROOM: f32 = crate::theme::SCROLL_BAR_WIDTH + 2.0;

/// The settings as their own native window, for `Context::show_viewport_immediate`.
pub fn window(title: impl Into<String>) -> ViewportBuilder {
    ViewportBuilder::default()
        .with_title(title)
        .with_inner_size(WINDOW_SIZE)
        .with_min_inner_size(MIN_WINDOW_SIZE)
}

/// An entry of the side bar. `P` is how the application tells its pages apart.
#[derive(Clone, Copy, Debug)]
pub struct Page<'a, P> {
    pub id: P,
    pub name: &'a str,
    pub icon: Icon,
}

/// A titled box of rows on a page: the unit that search finds.
#[derive(Clone, Copy, Debug)]
pub struct Group<'a, P> {
    pub page: P,
    pub title: &'a str,
    /// What search looks at besides the title and the name of the page: the labels of the rows.
    pub terms: &'a [&'a str],
}

/// The texts of the window itself.
#[derive(Clone, Copy, Debug)]
pub struct Texts<'a> {
    /// The hint in the empty search field.
    pub search: &'a str,
    pub clear_search: &'a str,
    /// Shown instead of a page when nothing matches the search.
    pub nothing_found: &'a str,
    /// The note at the bottom of the side bar that changes apply at once.
    pub applies_at_once: &'a str,
    /// The title of a group among the search results, from the names of its page and itself, such as
    /// "Page › Group".
    pub found: fn(page: &str, group: &str) -> String,
}

/// Everything the window shows, in this order.
#[derive(Clone, Copy, Debug)]
pub struct Catalog<'a, P> {
    pub texts: Texts<'a>,
    pub pages: &'a [Page<'a, P>],
    pub groups: &'a [Group<'a, P>],
}

impl<P: PartialEq> Catalog<'_, P> {
    fn page_name(&self, group: &Group<'_, P>) -> &str {
        let page = self.pages.iter().find(|page| page.id == group.page);
        page.map_or("", |page| page.name)
    }

    /// Whether the lowercase `query` is part of the group title, its page or one of its rows.
    fn matches(&self, group: &Group<'_, P>, query: &str) -> bool {
        let has = |text: &str| text.to_lowercase().contains(query);
        has(group.title) || has(self.page_name(group)) || group.terms.iter().any(|term| has(term))
    }
}

/// What the application is asked to draw.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part<P> {
    /// Between the heading of the page and its scrolling rows, for something that must stay in view,
    /// such as a preview. It should not be wider than [`PAGE_WIDTH`]. Most pages draw nothing here.
    Header(P),
    /// The rows of the group with this index in the catalog.
    Group(usize),
}

/// Which page is open and what is searched for.
#[derive(Clone, Debug)]
pub struct SettingsView<P> {
    page: P,
    query: String,
}

impl<P: Copy + PartialEq> SettingsView<P> {
    pub fn new(page: P) -> Self {
        Self {
            page,
            query: String::new(),
        }
    }

    pub fn page(&self) -> P {
        self.page
    }

    /// Shows `page` and leaves the search.
    pub fn open(&mut self, page: P) {
        self.page = page;
        self.query.clear();
    }

    pub fn is_searching(&self) -> bool {
        !self.query.trim().is_empty()
    }

    /// Draws the window into `ui`; `draw` is called for each part that is visible. Returns whether
    /// the user asked with Esc to close it: Esc closes an open list first, then empties the search.
    pub fn show(
        &mut self,
        ui: &mut Ui,
        catalog: &Catalog<'_, P>,
        draw: impl FnMut(&mut Ui, Part<P>),
    ) -> bool {
        let close = self.handle_escape(ui);
        let colors = theme::colors(ui.ctx());
        let margin = Margin::same(CONTENT_PADDING);
        Panel::left("settings-sidebar")
            .resizable(false)
            .exact_size(SIDEBAR_WIDTH)
            .frame(Frame::new().fill(colors.panel).inner_margin(margin))
            .show(ui, |ui| self.sidebar(ui, catalog));
        CentralPanel::default()
            .frame(Frame::new().fill(colors.bg).inner_margin(margin))
            .show(ui, |ui| self.content(ui, catalog, draw));
        close
    }

    fn query(&self) -> String {
        self.query.trim().to_lowercase()
    }

    /// The groups to show: those the search finds on all pages, else those of the open page.
    fn visible(&self, catalog: &Catalog<'_, P>) -> Vec<usize> {
        let query = self.query();
        let wanted = |group: &Group<'_, P>| {
            if self.is_searching() {
                catalog.matches(group, &query)
            } else {
                group.page == self.page
            }
        };
        let groups = catalog.groups.iter().enumerate();
        groups.filter(|(_, g)| wanted(g)).map(|(i, _)| i).collect()
    }

    fn content(
        &self,
        ui: &mut Ui,
        catalog: &Catalog<'_, P>,
        mut draw: impl FnMut(&mut Ui, Part<P>),
    ) {
        rows::page_metrics(ui);
        if !self.is_searching() {
            self.heading(ui, catalog);
            draw(ui, Part::Header(self.page));
        }
        let groups = self.visible(catalog);
        if groups.is_empty() {
            let none = RichText::new(catalog.texts.nothing_found).weak();
            ui.vertical_centered(|ui| ui.label(none));
            return;
        }
        // Each page and the search results keep their own scroll position.
        let open = catalog.pages.iter().position(|page| page.id == self.page);
        ScrollArea::vertical()
            .id_salt((open, self.is_searching()))
            .auto_shrink(false)
            .show(ui, |ui| {
                let width = ui.available_width() - SCROLL_BAR_ROOM;
                ui.set_max_width(width.min(PAGE_WIDTH));
                for index in groups {
                    let title = self.title(catalog, &catalog.groups[index]);
                    rows::group(ui, &title, |ui| draw(ui, Part::Group(index)));
                }
            });
    }

    fn heading(&self, ui: &mut Ui, catalog: &Catalog<'_, P>) {
        let page = catalog.pages.iter().find(|page| page.id == self.page);
        let name = page.map_or("", |page| page.name);
        ui.label(RichText::new(name).heading().strong());
        ui.add_space(TITLE_GAP);
    }

    fn title(&self, catalog: &Catalog<'_, P>, group: &Group<'_, P>) -> String {
        if self.is_searching() {
            return (catalog.texts.found)(catalog.page_name(group), group.title);
        }
        group.title.to_owned()
    }

    fn handle_escape(&mut self, ui: &Ui) -> bool {
        if Popup::is_any_open(ui.ctx())
            || !ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape))
        {
            return false;
        }
        let close = !self.is_searching();
        self.query.clear();
        close
    }
}

#[cfg(test)]
mod tests;
