use super::fields::{ShortcutEdit, folder_row, shortcut_row, text_row};
use super::rows::{Row, choice_row, info, toggle_row, warning};
use super::*;
use egui::accesskit::Role;
use egui::vec2;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Hash)]
enum Tab {
    General,
    Files,
}

struct State {
    view: SettingsView<Tab>,
    drawn: Vec<Part<Tab>>,
    close: bool,
}

const TEXTS: Texts<'_> = Texts {
    search: "Search",
    clear_search: "Clear search",
    nothing_found: "Nothing found",
    applies_at_once: "Changes apply at once.",
    found: |page, group| format!("{page} › {group}"),
};

fn harness() -> Harness<'static, State> {
    let state = State {
        view: SettingsView::new(Tab::General),
        drawn: Vec::new(),
        close: false,
    };
    let page = |id, name| Page {
        id,
        name,
        icon: Icon::SETTINGS,
    };
    let group = |page, title, terms: &'static [&'static str]| Group { page, title, terms };
    Harness::builder().with_size(WINDOW_SIZE).build_ui_state(
        move |ui, state: &mut State| {
            let catalog = Catalog {
                texts: TEXTS,
                pages: &[page(Tab::General, "General"), page(Tab::Files, "Files")],
                groups: &[
                    group(Tab::General, "Start", &["Remember"]),
                    group(Tab::Files, "Output", &["Folder"]),
                ],
            };
            state.drawn.clear();
            let drawn = &mut state.drawn;
            state.close |= state.view.show(ui, &catalog, |ui, part| {
                drawn.push(part);
                ui.label(format!("{part:?}"));
            });
        },
        state,
    )
}

fn search(harness: &mut Harness<'static, State>, text: &str) {
    harness.get_by_role(Role::TextInput).focus();
    harness.run();
    harness.get_by_role(Role::TextInput).type_text(text);
    harness.run();
}

#[test]
fn a_page_shows_its_header_and_its_groups() {
    let mut harness = harness();
    let general = [Part::Header(Tab::General), Part::Group(0)];
    assert_eq!(harness.state().drawn, general);
    harness.get_by_role_and_label(Role::Tab, "Files").click();
    harness.run();
    assert_eq!(harness.state().view.page(), Tab::Files);
    let files = [Part::Header(Tab::Files), Part::Group(1)];
    assert_eq!(harness.state().drawn, files);
}

#[test]
fn search_finds_groups_of_every_page_by_title_page_and_term() {
    for query in ["OUTPUT", "files", "fold"] {
        let mut harness = harness();
        search(&mut harness, query);
        assert_eq!(harness.state().drawn, [Part::Group(1)], "{query}");
        harness.get_by_label("Files › Output");
    }
}

#[test]
fn search_without_a_match_says_so_and_can_be_cleared() {
    let mut harness = harness();
    search(&mut harness, "zzzz");
    harness.get_by_label("Nothing found");
    assert!(harness.state().drawn.is_empty());
    harness.get_by_label("Clear search").click();
    harness.run();
    assert!(!harness.state().view.is_searching());
}

#[test]
fn esc_empties_the_search_first_and_then_closes() {
    let mut harness = harness();
    search(&mut harness, "output");
    harness.key_press(Key::Escape);
    harness.run();
    assert!(!harness.state().view.is_searching());
    assert!(!harness.state().close);
    harness.key_press(Key::Escape);
    harness.run();
    assert!(harness.state().close);
}

#[derive(Default)]
struct Values {
    on: bool,
    kind: u8,
    text: String,
    shortcut: String,
    edit: Option<ShortcutEdit>,
    pick: bool,
    theme: String,
}

fn rows_harness(values: Values) -> Harness<'static, Values> {
    Harness::builder()
        .with_size(vec2(700.0, 1600.0))
        .build_ui_state(
            |ui, v: &mut Values| {
                rows::page_metrics(ui);
                rows::group(ui, "Rows", |ui| {
                    toggle_row(ui, Row::new("Sound"), &mut v.on);
                    let kinds = [(0, "PNG".to_owned()), (1, "JPEG".to_owned())];
                    choice_row(ui, Row::new("Format"), "format", &mut v.kind, &kinds);
                    text_row(ui, Row::new("Name").help("What it is called."), &mut v.text);
                    v.pick |= folder_row(ui, "Folder", Path::new("/pictures"), "Choose folder…");
                    let row = Row::new("Quit").error((v.shortcut == "?").then_some("Not a key."));
                    let edit = shortcut_row(ui, row, &mut v.shortcut, "ctrl+q", "Reset");
                    v.edit = v.edit.or(edit);
                    info(ui, "Good to know.");
                    warning(ui, "Be careful.");
                });
                let choices = ThemeChoice::built_in("System", "Dark", "Light");
                theme_tiles(ui, &choices, &mut v.theme);
            },
            values,
        )
}

#[test]
fn the_rows_change_their_values() {
    let mut harness = rows_harness(Values::default());
    harness.get_by_role_and_label(Role::Switch, "Sound").click();
    harness.run();
    assert!(harness.state().on);
    harness.get_by_role(Role::ComboBox).click();
    harness.run();
    harness.get_by_label("JPEG").click();
    harness.run();
    assert_eq!(harness.state().kind, 1);
    harness.get_by_label("Choose folder…").click();
    harness.run();
    assert!(harness.state().pick);
}

#[test]
fn a_wrong_shortcut_shows_its_error_and_can_be_reset() {
    let mut harness = rows_harness(Values {
        shortcut: "?".into(),
        ..Values::default()
    });
    harness.get_by_label("Not a key.");
    harness.get_by_label("Reset").click();
    harness.run();
    assert_eq!(harness.state().shortcut, "ctrl+q");
    assert_eq!(harness.state().edit, Some(ShortcutEdit::Reset));
    assert!(harness.query_by_label("Not a key.").is_none());
}

#[test]
fn a_theme_is_picked_from_its_tile_and_an_unknown_one_shows_as_the_default() {
    let mut harness = rows_harness(Values {
        theme: "gone".into(),
        ..Values::default()
    });
    let dark = harness.get_by_role_and_label(Role::RadioButton, "Dark");
    assert!(dark.accesskit_node().toggled().is_some());
    harness
        .get_by_role_and_label(Role::RadioButton, "Dracula")
        .click();
    harness.run();
    assert_eq!(harness.state().theme, "dracula");
}

#[test]
fn every_built_in_theme_is_offered_once_after_the_system() {
    let choices = ThemeChoice::built_in("System", "Dunkel", "Hell");
    assert_eq!(choices.len(), theme::all().len() + 1);
    assert_eq!(choices[0].id, theme::SYSTEM);
    assert_eq!(choices[0].previews.len(), 2);
    let named = |id: &str| choices.iter().find(|c| c.id == id).unwrap().name.as_str();
    assert_eq!((named("dark"), named("light")), ("Dunkel", "Hell"));
    assert!(choices.iter().all(|choice| !choice.name.is_empty()));
}
