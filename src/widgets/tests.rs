use super::*;
use crate::icons::Icon;
use egui::{Key, Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};

fn labelled_row(width: f32) -> Harness<'static> {
    Harness::builder()
        .with_size(vec2(width, 80.0))
        .build_ui(|ui| {
            fit_row(ui, 2, |ui, level, side| match side {
                Side::Start => {
                    let text = if level >= 1 {
                        "A"
                    } else {
                        "A rather long first label"
                    };
                    ui.add(Button::new(text));
                }
                Side::End => {
                    let text = if level >= 2 {
                        "B"
                    } else {
                        "A rather long second label"
                    };
                    ui.add(Button::new(text));
                }
            });
        })
}

#[test]
fn a_wide_row_keeps_every_label() {
    let harness = labelled_row(600.0);
    harness.get_by_label("A rather long first label");
    harness.get_by_label("A rather long second label");
}

#[test]
fn a_narrower_row_drops_labels_in_the_declared_order() {
    let harness = labelled_row(260.0);
    harness.get_by_label("A");
    harness.get_by_label("A rather long second label");
    let harness = labelled_row(120.0);
    harness.get_by_label("A");
    let end = harness.get_by_label("B").rect();
    assert!(end.right() <= 120.0, "{end:?}");
}

#[test]
fn the_arrow_keys_move_inside_a_segmented_control() {
    let mut harness = Harness::new_ui_state(
        |ui, picked: &mut u8| {
            let segments = [Segment::new(0, "One"), Segment::new(1, "Two")];
            *picked = segmented(ui, *picked, &segments).unwrap_or(*picked);
        },
        0,
    );
    harness.get_by_label("One").focus();
    harness.run();
    harness.key_press(Key::ArrowRight);
    harness.run();
    assert!(harness.get_by_label("Two").is_focused());
    harness.key_press(Key::Enter);
    harness.run();
    assert_eq!(*harness.state(), 1);
}

#[test]
fn a_toggle_is_a_named_switch() {
    let mut harness = Harness::new_ui_state(
        |ui, on: &mut bool| {
            toggle(ui, on, "Sound");
        },
        false,
    );
    harness.get_by_role_and_label(Role::Switch, "Sound").click();
    harness.run();
    assert!(*harness.state());
}

#[test]
fn an_icon_button_is_named_and_a_menu_opens_from_it() {
    let mut harness = Harness::new_ui_state(
        |ui, chosen: &mut bool| {
            let more = ui.add(Button::icon_only(Icon::MORE, "More"));
            menu(&more, |ui| {
                let item = MenuItem::new(Icon::POWER, "Quit").shortcut("Ctrl+Q");
                *chosen |= ui.add(item).clicked();
            });
        },
        false,
    );
    harness.get_by_label("More").click();
    harness.run();
    harness.get_by_label("Quit").click();
    harness.run();
    assert!(*harness.state());
}

#[test]
fn a_slider_is_named_has_its_value_and_takes_the_arrow_keys() {
    let mut harness = Harness::new_ui_state(
        |ui, value: &mut u32| {
            ui.add(ValueSlider::new(value, 0..=10, "Delay"));
        },
        4,
    );
    let slider = harness.get_by_role_and_label(Role::Slider, "Delay");
    assert_eq!(slider.accesskit_node().numeric_value(), Some(4.0));
    slider.focus();
    harness.run();
    harness.key_press(Key::ArrowRight);
    harness.run();
    assert_eq!(*harness.state(), 5);
    harness.key_press(Key::ArrowLeft);
    harness.key_press(Key::ArrowLeft);
    harness.run();
    assert_eq!(*harness.state(), 3);
    harness.get_by_label("3");
}

#[test]
fn the_static_widgets_draw() {
    let mut harness = Harness::new_ui(|ui| {
        let tone = crate::theme::colors(ui.ctx()).accent;
        corner_brackets(ui.painter(), ui.max_rect(), tone, 16.0, 8.0);
        busy(ui, 20.0);
        pulsing_dot(ui, tone);
        ui.horizontal(bar_separator);
        kbd(ui, "Ctrl+1");
        swatch(ui, None, "Custom", false);
        setting_row(ui, "Name", Some("Help"), 36.0, |ui, _| {
            toggle(ui, &mut false, "Name");
        });
        let (main, more) = split_button(
            ui,
            Button::new("Save").kind(Kind::Primary),
            Button::icon_only(Icon::CHEVRON_UP, "Ways").kind(Kind::Primary),
        );
        assert!(main.rect.right() < more.rect.left());
        popover(&more, |ui| {
            ui.label("Panel");
        });
    });
    harness.run_steps(2);
    harness.get_by_label("Ctrl+1");
    harness.get_by_label("Custom");
    harness.get_by_label("Save");
}

fn cards_clicked(width: f32, click: &str) -> Option<usize> {
    let card = |name, help, enabled| Card {
        name,
        help,
        keys: vec!["Ctrl+1".into()],
        last: enabled,
        enabled,
    };
    let mut harness = Harness::builder()
        .with_size(vec2(width, 500.0))
        .build_ui_state(
            |ui, clicked: &mut Option<usize>| {
                let cards = [
                    card("Open", "A file from this computer.", true),
                    card("Scan", "No scanner was found on this computer.", false),
                ];
                let screen = StartScreen {
                    title: "Where is it?",
                    cards: &cards,
                    tone: crate::theme::colors(ui.ctx()).accent,
                    below: 32.0,
                };
                let picked = start_screen(ui, &screen, |ui, _, width| {
                    ui.allocate_space(vec2(width, width * PICTURE_RATIO));
                });
                *clicked = clicked.or(picked);
            },
            None,
        );
    let (open, scan) = (harness.get_by_label("Open"), harness.get_by_label("Scan"));
    assert_eq!(open.rect().size(), scan.rect().size());
    assert!(open.rect().right() < scan.rect().left());
    harness.get_by_label(click).click();
    harness.run();
    *harness.state()
}

#[test]
fn a_card_acts_at_once_unless_it_is_not_available() {
    for width in [400.0, 1200.0] {
        assert_eq!(cards_clicked(width, "Open"), Some(0));
        assert_eq!(cards_clicked(width, "Scan"), None);
    }
}

#[test]
fn menu_entries_are_compact_and_a_small_gap_apart() {
    let mut harness = Harness::new_ui(|ui| {
        let more = ui.add(Button::icon_only(Icon::MORE, "More"));
        menu(&more, |ui| {
            ui.add(MenuItem::new(Icon::SAVE, "Save"));
            ui.add(MenuItem::new(Icon::COPY, "Copy"));
            ui.add(Button::icon_only(Icon::CANCEL, "Remove").compact());
        });
    });
    harness.get_by_label("More").click();
    harness.run();
    let save = harness.get_by_label("Save").rect();
    let copy = harness.get_by_label("Copy").rect();
    assert_eq!(save.height(), MENU_ITEM_HEIGHT);
    assert_eq!(copy.top() - save.bottom(), MENU_GAP);
    assert_eq!(
        harness.get_by_label("Remove").rect().height(),
        MENU_ITEM_HEIGHT
    );
}

#[derive(Default)]
struct Strip {
    clicked: bool,
    closed: bool,
    truncated: bool,
    width: f32,
    step: Option<f32>,
}

fn strip(title: &'static str, offset: f32, max: f32) -> Harness<'static, Strip> {
    Harness::builder()
        .with_size(vec2(400.0, 80.0))
        .build_ui_state(
            move |ui, state: &mut Strip| {
                let tab = Tab::new(title, "Close tab").selected(true);
                state.width = tab.width(ui);
                let at = egui::Rect::from_min_size(egui::pos2(40.0, 0.0), vec2(state.width, 36.0));
                let shown = tab.show(ui, at, title);
                state.clicked |= shown.response.clicked();
                state.closed |= shown.closed;
                state.truncated = shown.truncated;
                let side = |x| egui::Rect::from_min_size(egui::pos2(x, 40.0), vec2(32.0, 32.0));
                let names = ["Back", "Forward"];
                let step = tab_arrows(ui, [side(0.0), side(40.0)], names, offset, max);
                state.step = state.step.or(step);
            },
            Strip::default(),
        )
}

/// The horizontal lines of one frame, as (from, to).
fn lines(harness: &Harness<'_, Strip>) -> Vec<(f32, f32)> {
    let horizontal = |shape: &egui::Shape| match shape {
        egui::Shape::LineSegment { points, .. } => Some((points[0].x, points[1].x)),
        _ => None,
    };
    let shapes = harness.output().shapes.iter();
    shapes
        .filter_map(|clipped| horizontal(&clipped.shape))
        .collect()
}

#[test]
fn the_outline_of_the_selected_tab_runs_on_across_the_strip() {
    let harness = strip("demo", 0.0, 0.0);
    let lines = lines(&harness);
    assert!(lines.iter().any(|(from, _)| *from <= 8.0), "{lines:?}");
    assert!(lines.iter().any(|(_, to)| *to >= 392.0), "{lines:?}");
}

#[test]
fn a_tab_is_selected_and_closed_by_different_clicks() {
    let mut harness = strip("demo", 0.0, 0.0);
    harness.get_by_role_and_label(Role::Tab, "demo").click();
    harness.run();
    assert!(harness.state().clicked && !harness.state().closed);
    harness.get_by_label("Close tab").click();
    harness.run();
    assert!(harness.state().closed);
}

#[test]
fn a_long_title_is_cut_off_at_the_largest_width() {
    let harness = strip(
        "A title that is much too long to fit into any tab",
        0.0,
        0.0,
    );
    assert_eq!(harness.state().width, TAB_MAX_WIDTH);
    assert!(harness.state().truncated);
    assert!(!strip("demo", 0.0, 0.0).state().truncated);
}

#[test]
fn arrows_show_on_overflow_and_stop_at_the_ends() {
    assert!(strip("demo", 0.0, 0.0).query_by_label("Back").is_none());
    let mut harness = strip("demo", 0.0, 100.0);
    harness.get_by_label("Back").click();
    harness.run();
    assert_eq!(harness.state().step, None);
    harness.get_by_label("Forward").click();
    harness.run();
    assert_eq!(harness.state().step, Some(1.0));
}
