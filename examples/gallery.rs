//! Every component on one page, a start screen and a settings window: `cargo run --example gallery`.
//! Read it to see how an application is put together from this crate.

use egui::{CentralPanel, Frame, Margin, Panel, RichText, ScrollArea, Ui, ViewportId};
use egui_theme::icons::Icon;
use egui_theme::settings::fields::{color_row, folder_row, shortcut_row, text_row};
use egui_theme::settings::rows::{Row, choice_row, group, info, slider_row, toggle_row, warning};
use egui_theme::settings::{
    self, Catalog, Group, Page, Part, SettingsView, Texts, ThemeChoice, theme_tiles,
};
use egui_theme::theme;
use egui_theme::toast::{Level, Toast, Toasts};
use egui_theme::widgets::{
    Button, CONTENT_PADDING, Card, Kind, MenuItem, PICTURE_RATIO, Segment, Side, StartScreen,
    TAB_CURVE, TAB_HEIGHT, TAB_SCROLL_WIDTH, Tab as TabWidget, ValueSlider, bar_frame,
    bar_separator, busy, fit_row, kbd, menu, popover, pulsing_dot, segmented, split_button,
    start_screen, swatch, tab_arrows, tab_strip_frame, toggle,
};
use std::path::Path;

/// What a real application stores.
#[derive(Clone, PartialEq)]
struct Values {
    theme: String,
    sound: bool,
    volume: u32,
    format: u8,
    name: String,
    colour: [u8; 3],
    quit: String,
}

#[derive(Clone, Copy, PartialEq)]
enum Screen {
    Start,
    Components,
}

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    General,
    Shortcuts,
    Appearance,
}

/// The tabs of the gallery's own tab strip.
struct Documents {
    names: Vec<&'static str>,
    active: usize,
    offset: f32,
}

impl Default for Documents {
    fn default() -> Self {
        let names = vec![
            "demo",
            "Documents",
            "Pictures",
            "Downloads",
            "Projects",
            "website",
            "assets",
            "Holiday photos of last summer",
            "Reports",
            "Music",
            "Videos",
            "Notes",
        ];
        Self {
            names,
            active: 1,
            offset: 0.0,
        }
    }
}

struct Gallery {
    documents: Documents,
    screen: Screen,
    values: Values,
    settings: Option<SettingsView<Tab>>,
    toasts: Toasts<&'static str>,
}

impl eframe::App for Gallery {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        let panel = theme::colors(ui.ctx()).panel;
        Panel::top("top")
            .frame(bar_frame(panel))
            .show(ui, |ui| self.top_bar(ui));
        if self.screen == Screen::Components {
            Panel::bottom("bottom")
                .frame(bar_frame(panel))
                .show(ui, |ui| self.action_bar(ui));
        }
        let page = Frame::NONE.fill(theme::colors(ui.ctx()).bg);
        CentralPanel::default()
            .frame(page)
            .show(ui, |ui| match self.screen {
                Screen::Start => self.start(ui),
                Screen::Components => self.components(ui),
            });
        self.show_settings(ui.ctx());
        if let Some(answer) = self.toasts.show(ui.ctx(), 56.0, "Dismiss") {
            println!("{answer}");
        }
    }
}

impl Gallery {
    fn new(ctx: &egui::Context) -> Self {
        let values = Values {
            theme: theme::DEFAULT_THEME.into(),
            sound: true,
            volume: 60,
            format: 0,
            name: "Untitled".into(),
            colour: [0x38, 0xBD, 0xF8],
            quit: "ctrl+q".into(),
        };
        theme::apply(ctx, &theme::resolve(&values.theme, ctx.system_theme()));
        Self {
            documents: Documents::default(),
            screen: Screen::Start,
            values,
            settings: None,
            toasts: Toasts::default(),
        }
    }

    /// The label of the button goes first when the window gets narrow.
    fn top_bar(&mut self, ui: &mut Ui) {
        fit_row(ui, 1, |ui, level, side| match side {
            Side::Start => {
                let screens = [
                    Segment::new(Screen::Start, "Start").icon(Icon::PLAY),
                    Segment::new(Screen::Components, "Components").icon(Icon::OPTIONS),
                ];
                self.screen = segmented(ui, self.screen, &screens).unwrap_or(self.screen);
            }
            Side::End => {
                let settings = Button::new("Settings")
                    .icon(Icon::SETTINGS)
                    .text((level < 1).then_some("Settings"))
                    .shortcut("Ctrl+,");
                if ui.add(settings).clicked() {
                    self.settings = Some(SettingsView::new(Tab::General));
                }
            }
        });
    }

    fn action_bar(&mut self, ui: &mut Ui) {
        let mut said = None;
        fit_row(ui, 0, |ui, _, side| match side {
            Side::Start => {
                ui.label(RichText::new("1920 × 1080").small().weak());
            }
            Side::End => {
                let discard = Button::new("Discard").icon(Icon::DISCARD);
                if ui.add(discard.kind(Kind::Ghost)).clicked() {
                    said = Some(Toast::new(Level::Error, "The file could not be deleted."));
                }
                bar_separator(ui);
                let save = Button::new("Save").icon(Icon::SAVE).kind(Kind::Primary);
                let more = Button::icon_only(Icon::CHEVRON_UP, "More ways to save");
                let (save, more) =
                    split_button(ui, save.shortcut("Ctrl+S"), more.kind(Kind::Primary));
                menu(&more, |ui| {
                    ui.add(MenuItem::new(Icon::SAVE_AS, "Save as…").shortcut("Ctrl+Shift+S"));
                });
                if save.clicked() {
                    let toast = Toast::new(Level::Info, "Saved to /home/me/Untitled.png");
                    said = Some(toast.action(Icon::OPEN_FOLDER, "Open folder", "open the folder"));
                }
            }
        });
        if let Some(toast) = said {
            self.toasts.push(toast, ui.input(|input| input.time));
        }
    }

    fn start(&mut self, ui: &mut Ui) {
        let card = |name, help, key: &str, last, enabled| Card {
            name,
            help,
            keys: vec![key.to_owned()],
            last,
            enabled,
        };
        let cards = [
            card("New document", "Starts empty.", "Ctrl+N", true, true),
            card(
                "Open file",
                "Any file from this computer.",
                "Ctrl+O",
                false,
                true,
            ),
            card("Scan", "No scanner was found.", "Ctrl+D", false, false),
        ];
        let screen = StartScreen {
            title: "What do you want to work on?",
            cards: &cards,
            tone: theme::colors(ui.ctx()).accent,
            below: 0.0,
        };
        let icons = [Icon::PEN, Icon::OPEN_FOLDER, Icon::MONITOR];
        let picked = start_screen(ui, &screen, |ui, index, width| {
            let size = egui::vec2(width, width * PICTURE_RATIO);
            let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
            let at = egui::Rect::from_center_size(rect.center(), egui::Vec2::splat(40.0));
            egui_theme::icons::image(ui.ctx(), icons[index], 40.0)
                .tint(theme::colors(ui.ctx()).dim)
                .paint_at(ui, at);
        });
        if picked.is_some() {
            self.screen = Screen::Components;
        }
    }

    fn components(&mut self, ui: &mut Ui) {
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            Frame::NONE
                .inner_margin(Margin::same(CONTENT_PADDING))
                .show(ui, |ui| {
                    buttons(ui);
                    tabs(ui, &mut self.documents);
                    self.inputs(ui);
                    states(ui);
                });
        });
    }

    fn inputs(&mut self, ui: &mut Ui) {
        ui.strong("Choices and values");
        ui.horizontal_wrapped(|ui| {
            let formats = [Segment::new(0, "PNG"), Segment::new(1, "JPEG")];
            self.values.format =
                segmented(ui, self.values.format, &formats).unwrap_or(self.values.format);
            toggle(ui, &mut self.values.sound, "Sound");
            ui.label("Sound");
            ui.add(ValueSlider::new(&mut self.values.volume, 0..=100, "Volume").width(140.0));
            for (name, colour) in [
                ("Red", egui::Color32::from_rgb(0xE5, 0x48, 0x4D)),
                ("Blue", egui::Color32::from_rgb(0x00, 0x90, 0xFF)),
            ] {
                swatch(ui, Some(colour), name, name == "Blue");
            }
            swatch(ui, None, "Custom colour", false);
        });
        ui.add_space(8.0);
    }

    fn show_settings(&mut self, ctx: &egui::Context) {
        let Some(mut view) = self.settings.take() else {
            return;
        };
        let before = self.values.clone();
        let window = settings::window("Settings");
        let id = ViewportId::from_hash_of("settings");
        let close = ctx.show_viewport_immediate(id, window, |ui, _| {
            let close = view.show(ui, &catalog(), |ui, part| self.setting(ui, part));
            close || ui.input(|input| input.viewport().close_requested())
        });
        // A real application stores its settings here.
        if self.values != before {
            let theme = theme::resolve(&self.values.theme, ctx.system_theme());
            theme::apply(ctx, &theme);
        }
        self.settings = (!close).then_some(view);
    }

    /// The indices are the positions in [`catalog`].
    fn setting(&mut self, ui: &mut Ui, part: Part<Tab>) {
        match part {
            Part::Group(0) => self.sound_rows(ui),
            Part::Group(1) => self.file_rows(ui),
            Part::Group(2) => {
                let error = self.values.quit.is_empty();
                let row = Row::new("Quit").error(error.then_some("Type a shortcut."));
                shortcut_row(ui, row, &mut self.values.quit, "ctrl+q", "Reset to default");
            }
            Part::Group(3) => settings::rows::line(ui, |ui| {
                let choices = ThemeChoice::built_in("System", "Dark", "Light");
                theme_tiles(ui, &choices, &mut self.values.theme);
            }),
            Part::Group(_) | Part::Header(_) => {}
        }
    }

    fn sound_rows(&mut self, ui: &mut Ui) {
        let row = Row::new("Sound").help("Plays a short sound when a task is done.");
        toggle_row(ui, row, &mut self.values.sound);
        let row = Row::new("Volume").sub().enabled(self.values.sound);
        let slider = ValueSlider::new(&mut self.values.volume, 0..=100, "Volume");
        slider_row(ui, row, slider.format(|volume| format!("{volume} %")));
        warning(ui, "Others in the room can hear it too.");
    }

    fn file_rows(&mut self, ui: &mut Ui) {
        if folder_row(
            ui,
            "Folder",
            Path::new("/home/me/Pictures"),
            "Choose folder…",
        ) {
            println!("open the folder dialog");
        }
        let preview = format!("Preview: {}.png", self.values.name);
        let row = Row::new("File name").help(preview.as_str());
        text_row(ui, row, &mut self.values.name);
        let formats = [(0, "PNG".to_owned()), (1, "JPEG".to_owned())];
        choice_row(
            ui,
            Row::new("Format"),
            "format",
            &mut self.values.format,
            &formats,
        );
        color_row(ui, Row::new("Highlight colour"), &mut self.values.colour);
        info(ui, "Existing files are never overwritten.");
    }
}

fn catalog() -> Catalog<'static, Tab> {
    const fn page(id: Tab, name: &str, icon: Icon) -> Page<'_, Tab> {
        Page { id, name, icon }
    }
    const PAGES: &[Page<'_, Tab>] = &[
        page(Tab::General, "General", Icon::SETTINGS),
        page(Tab::Shortcuts, "Shortcuts", Icon::KEYBOARD),
        page(Tab::Appearance, "Appearance", Icon::PALETTE),
    ];
    const fn part(
        page: Tab,
        title: &'static str,
        terms: &'static [&'static str],
    ) -> Group<'static, Tab> {
        Group { page, title, terms }
    }
    const GROUPS: &[Group<'_, Tab>] = &[
        part(Tab::General, "Sound", &["Volume"]),
        part(
            Tab::General,
            "Files",
            &["Folder", "File name", "Format", "Highlight colour"],
        ),
        part(Tab::Shortcuts, "In the window", &["Quit"]),
        part(Tab::Appearance, "Theme", &[]),
    ];
    Catalog {
        texts: Texts {
            search: "Search settings",
            clear_search: "Clear search",
            nothing_found: "No setting matches.",
            applies_at_once: "Changes apply at once.",
            found: |page, group| format!("{page} › {group}"),
        },
        pages: PAGES,
        groups: GROUPS,
    }
}

fn buttons(ui: &mut Ui) {
    ui.strong("Buttons");
    ui.horizontal_wrapped(|ui| {
        let kinds = [
            ("Normal", Kind::Normal),
            ("Primary", Kind::Primary),
            ("Danger", Kind::Danger),
            ("Ghost", Kind::Ghost),
        ];
        for (name, kind) in kinds {
            ui.add(Button::new(name).icon(Icon::APPLY).kind(kind));
        }
        ui.add(Button::new("Selected").selected(true));
        ui.add_enabled(false, Button::new("Disabled"));
        let options = ui.add(Button::new("Popover").trailing(Icon::CHEVRON_DOWN));
        popover(&options, |ui| {
            ui.label("Options that stay open until a click outside.");
        });
        ui.add(Button::icon_only(Icon::MORE, "More"));
        kbd(ui, "Ctrl+N");
    });
    ui.add_space(8.0);
}

/// The strip, the arrows it gets once the tabs don't fit, and the bar the selected tab flows into.
fn tabs(ui: &mut Ui, documents: &mut Documents) {
    ui.strong("Tabs");
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
        tab_strip_frame(ui.ctx()).show(ui, |ui| tab_row(ui, documents));
        let panel = theme::colors(ui.ctx()).panel;
        bar_frame(panel).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(documents.names.get(documents.active).copied().unwrap_or(""));
        });
    });
    ui.add_space(8.0);
}

fn tab_row(ui: &mut Ui, documents: &mut Documents) {
    let size = egui::vec2(ui.available_width(), TAB_HEIGHT);
    let (row, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    let side = egui::Vec2::splat(theme::CONTROL_HEIGHT);
    let view = row.shrink2(egui::vec2(side.x, 0.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(view));
    let output = ScrollArea::horizontal()
        .auto_shrink(false)
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
        .horizontal_scroll_offset(documents.offset)
        .show(&mut child, |ui| tab_list(ui, documents));
    let max = (output.content_size.x - output.inner_rect.width()).max(0.0);
    documents.offset = output.state.clamped_offset().x;
    let back = egui::Rect::from_min_size(row.min, side);
    let forward = egui::Rect::from_min_size(egui::pos2(row.right() - side.x, row.top()), side);
    let names = ["Scroll tabs left", "Scroll tabs right"];
    if let Some(step) = tab_arrows(ui, [back, forward], names, documents.offset, max) {
        documents.offset = (documents.offset + step * TAB_SCROLL_WIDTH).clamp(0.0, max);
    }
}

fn tab_list(ui: &mut Ui, documents: &mut Documents) {
    ui.spacing_mut().item_spacing.x = 0.0;
    let mut closed = None;
    ui.horizontal(|ui| {
        ui.add_space(TAB_CURVE);
        for (index, name) in documents.names.iter().enumerate() {
            let selected = index == documents.active;
            let separator = !selected && index > 0 && index - 1 != documents.active;
            let tab = TabWidget::new(name, "Close tab")
                .selected(selected)
                .separator(separator)
                .dot((*name == "website").then_some(theme::colors(ui.ctx()).accent));
            let size = egui::vec2(tab.width(ui), TAB_HEIGHT);
            let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
            let shown = tab.show(ui, rect, name);
            if shown.response.clicked() {
                documents.active = index;
            }
            if shown.closed || shown.response.middle_clicked() {
                closed = Some(index);
            }
        }
        ui.add_space(TAB_CURVE);
    });
    if let Some(index) = closed {
        documents.names.remove(index);
        documents.active = documents
            .active
            .min(documents.names.len().saturating_sub(1));
    }
}

fn states(ui: &mut Ui) {
    ui.strong("Activity");
    ui.horizontal(|ui| {
        busy(ui, 20.0);
        ui.label("Saving…");
        pulsing_dot(ui, theme::colors(ui.ctx()).error);
        ui.label("Recording");
    });
    ui.add_space(8.0);
    group(ui, "Rows in a box", |ui| {
        toggle_row(ui, Row::new("On"), &mut true);
        toggle_row(ui, Row::new("Not available").enabled(false), &mut false);
        info(ui, "Information that belongs to the rows around it.");
    });
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1100.0, 720.0])
            .with_min_inner_size([560.0, 420.0]),
        ..Default::default()
    };
    eframe::run_native(
        "egui-theme gallery",
        options,
        Box::new(|cc| Ok(Box::new(Gallery::new(&cc.egui_ctx)))),
    )
}
