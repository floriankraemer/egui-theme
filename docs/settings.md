# The settings window

This page describes how the settings work and look, for users of the crate and for anyone who rebuilds them with another toolkit.
Colours are the [tokens](design-system.md#tokens-what-the-interface-paints-with) and sizes the [units](design-system.md#units) of the design system.
The module `egui_theme::settings` implements all of it.

![Settings window: search and pages on the left, two titled boxes with rows on the right](screenshots/settings.png)

## Principles

1. **Everything applies at once.** There is no **OK**, **Apply** or **Cancel**. A change is visible, active and stored in the same moment, and a small note at the bottom left says so.
2. **Every setting is found in two ways:** by its page, and by search.
3. **One row, one setting.** The name is on the left and the control on the right, always in the same place, so the page can be scanned along two edges.
4. **Nothing disappears.** A setting that does not apply right now stays where it is, dimmed. Users learn where things are only when they do not move.
5. **The page explains itself.** Help stands below the name, not in a tooltip, and a problem is explained in the row that has it.
6. **Little nesting.** Pages hold groups, and groups hold rows. There are no sub-pages, tabs inside pages or "Advanced" sections.

## The window

It is a separate native window, not a dialog on top of the main one, so users can see the effect of a change next to it.
It is 960 × 640 at first and can be reduced to 600 × 420.
Opening it again while it is open brings it to the front.
`Ctrl+,` (`Cmd+,` on macOS) and a **Settings** button at the right end of the top bar open it.

```text
┌──────────────┬──────────────────────────────────────────┐
│ ⌕ Search     │ General                      page heading│
│              │ Sound                        group title │
│ ▣ General    │ ┌──────────────────────────────────────┐ │
│ ▢ Shortcuts  │ │ Sound                           ( ●) │ │
│ ▢ Appearance │ │ Plays a short sound …                │ │
│              │ ├──────────────────────────────────────┤ │
│              │ │   Volume                 ──●──   60 % │ │
│              │ └──────────────────────────────────────┘ │
│ Changes apply│ Files                                    │
│ at once.     │ ┌──────────────────────────────────────┐ │
└──────────────┴──────────────────────────────────────────┘
     216                       at most 760
```

| Part | Look |
| --- | --- |
| Side bar | 216 wide, fill `panel`, padding 12, does not scroll with the page |
| Page | Fill `bg`, padding 12. Its content is at most 760 wide and stays on the left in a larger window |
| Scroll bar | 12 on the right of the page are kept free, so that it never covers a control |

### Side bar

From top to bottom:

1. **Search field**, 32 high, with a `search` icon and the hint "Search settings". Once it has text, a clear button (`x`) appears on the right.
2. **Pages**, each 32 high with a 16 px icon and the name, 2 apart. The open one has the [selected look](design-system.md#states). Names that are too long wrap.
3. **The note** "Changes apply at once." at the very bottom, in small `dim` text.

### Page

The heading has size 18 in `strong` and stays in place while the groups below it scroll.
Each page keeps its own scroll position.
Something that must stay in view while the user changes rows, such as a preview, goes between the heading and the groups, followed by a `separator` line.
Make it lower when the window is low: Ferroshot uses 176, and 132 below a window height of 560.

![Settings page with a preview that stays in view above the rows](screenshots/settings-effects.png)

## Sorting settings into pages

- Name pages after what users want to do or change, not after modules of the program: **Save**, **Shortcuts**, **Appearance**.
- Use three to eight pages. With fewer than three, leave out the side bar entirely and reconsider whether you need the window.
- **General** is first and holds what happens at start, at the end and in the background. **Appearance** is last and holds the theme and the language.
- A page has one to five groups, and a group has one to eight rows. The group title says what the rows have in common, so rows need not repeat it.
- Put the setting changed most often first. Put a row that depends on another directly below it.
- Do not offer a setting for something the program can decide. Leave out settings that have no effect on this system, instead of showing them disabled forever.
- What users change all the time, such as the current tool or the delay, belongs in the main window. It is not repeated here.

## Group box

The title is in `strong`, 14 px, above the box.
The box has fill `panel`, a 1 px `border` outline, radius 8 and 12 px side padding, and always the full width of the page.
Rows have 10 px above and below and a 1 px `separator` line between them, but not before the first or after the last.
The next title follows after 16 px.

## Rows

A row has a name (`text`), optionally one or two lines of help below it (small, `dim`), and one control at the right edge, 16 px or more from the text.
The name is centred on the control when there is no help.

| Control | Size | Use it for | In the crate |
| --- | --- | --- | --- |
| Switch | 36 × 20 | On or off | `toggle_row` |
| Slider with value | Track 140, value column at least 44 | A number whose effect matters more than its value | `slider_row` |
| List | 248 × 32 | Three or more choices, or choices with long names | `choice_row` |
| Text field | 248 × 32 | A name or a pattern | `text_row` |
| Folder | Button **Choose folder…** | A folder. The current one is the help text, so a long path can wrap | `folder_row` |
| Colour | 48 × 24 | A colour. A click opens the colour picker | `color_row` |
| Shortcut | 248 × 32 in total | A key combination, see [Shortcuts](#shortcuts) | `shortcut_row` |
| Button | Normal button | Something that has to be done, such as **Refresh device list** | `Row::show` |
| Theme tiles | Full width | The theme, see [Themes](#themes) | `theme_tiles` |

Lists and fields share one width, so their left edges line up as well as the right ones.
Do not use checkboxes, radio buttons, spin boxes or primary buttons in the settings.

![Settings page with folders, text fields, lists, a switch and an information row](screenshots/settings-recording.png)

### Help text

- Write help only when the name leaves a question open. Most switches need none.
- Say what happens: "Plays a short sound when a task is done."
- For a pattern, the help is a live preview of the result: "Preview: Untitled.png".

### Dependent rows

A row that only matters because of the one above it is indented by 16 px.
When its parent is off, its name turns `dim`, its control has 45 % opacity and does not react, and its value is kept for later.

### Information, warnings and errors

| Kind | Look | Use |
| --- | --- | --- |
| Information | `info` icon and small text, both `dim`, as a row of its own | Explains the rows around it, such as placeholders of a pattern |
| Warning | `triangle-alert` icon in `warning`, small text in `text`, as a row of its own | A risk the user accepts with the choice above |
| Error | `circle-alert` icon and text in `error-text`, inside the row below its control. The field gets an `error` outline | The value is not accepted |

An error does not block anything.
The last accepted value stays active until the new one is valid, and the text the user typed stays in the field to be corrected.

## Shortcuts

A shortcut is edited as text, such as `ctrl+shift+s`, in a field with a reset button (`rotate-ccw`) beside it.

- Every key press is checked. A valid combination applies at once.
- An unreadable or already used combination shows an error that names the problem, or the action that has the combination.
- The reset button is disabled while the default is set, and its tooltip says what it does.
- Group the actions as users meet them, for example **Everywhere**, **In the window** and **In the editor**.
- Store only what differs from the defaults, so that better defaults reach existing users.

## Themes

![Theme tiles on the Appearance page, each painted in its own colours](screenshots/settings-themes.png)

Themes are picked by looking at them, not by name.

- Tiles are at least 132 wide and 76 high, 8 apart, and share the width of the box evenly.
- A tile has a preview, 44 high, painted in the colours of its theme: fill `panel`, a line in `text`, a shorter one in `dim` and a small block in `accent`. Below it stands the name in small text.
- The picked tile has a 2 px `accent` outline and a check before its name, so it can be recognised without colour.
- The first tile is **System**. It shows the dark and the light theme side by side and follows the operating system. **Dark** and **Light** come next, then all others.
- A click changes the whole application at once, including this window.

## Search

![Search results: groups of all pages with the page name in the title, pages without a match dimmed](screenshots/settings-search.png)

- Typing replaces the page with all matching groups of **all** pages. The heading and a pinned preview disappear.
- The search ignores case and finds any part of a word in the name of the page, the title of the group and the names of its rows.
- A group is shown whole, not only the row that matched, because rows need their neighbours to be understood. Its title becomes **Page › Group**.
- The results are the real rows. Users change the setting right there.
- In the side bar no page is selected, and pages without a match are dimmed. A click on a page ends the search and opens it.
- If nothing matches, one centred line in `dim` says so.
- Text in options and help is not searched. When users look for another word, add it to the search terms of the group.

## Keyboard and accessibility

- `Tab` goes through the search, the pages and then the rows in reading order. The focus ring is always visible.
- `Esc` steps back one thing per press: it closes an open list, then clears the search, then closes the window. It never undoes a change.
- Switches react to `Space` and `Enter`, sliders to the arrow keys.
- For screen readers, pages are tabs, theme tiles are radio buttons, switches are switches, and every control has the name of its row.
- Errors and warnings always have an icon and words, never only a colour.

## Narrow windows and long texts

- Names and help wrap. They are never shortened.
- When less than 112 px is left for the name, the control moves below it. This happens in long languages at the smallest window size and in narrow panels.
- The value of a list may be shortened with an ellipsis. The open list shows it in full.
- The side bar keeps its width. Long page names wrap.
- Check every page in the longest language at 600 × 420.

## Words

- Names are nouns or short statements in sentence case without a full stop: **File name**, **Remember the last mode**.
- Say what happens when the switch is on. Never write a negative name such as **Disable sound**.
- Help, information, warnings and errors are sentences with a full stop.
- Options of a list describe the result: **Show the window**, not **Mode 1**.
- Use the same words as in the main window and in the manual.

## Using it in an egui application

The application describes its pages and groups in a `Catalog` and draws the rows.
`SettingsView` does everything else on this page.

```rust
use egui_theme::icons::Icon;
use egui_theme::settings::rows::{Row, toggle_row};
use egui_theme::settings::{Catalog, Group, Page, Part, SettingsView, Texts};

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    General,
}

/// Returns whether the window should close.
fn settings(ui: &mut egui::Ui, view: &mut SettingsView<Tab>, sound: &mut bool) -> bool {
    let catalog = Catalog {
        texts: Texts {
            search: "Search settings",
            clear_search: "Clear search",
            nothing_found: "No setting matches.",
            applies_at_once: "Changes apply at once.",
            found: |page, group| format!("{page} › {group}"),
        },
        pages: &[Page { id: Tab::General, name: "General", icon: Icon::SETTINGS }],
        groups: &[Group { page: Tab::General, title: "Sound", terms: &["Play a sound"] }],
    };
    view.show(ui, &catalog, |ui, part| {
        if part == Part::Group(0) {
            toggle_row(ui, Row::new("Play a sound"), sound);
        }
    })
}
```

- Show it in its own window with `settings::window(title)` and `Context::show_viewport_immediate`.
- Compare the settings before and after `show`. When they differ, apply and store them.
- List the names of the rows in `terms`, or search will not find them. A test should check that every row is listed.
- `Part::Header(page)` is called for the open page, for a preview that stays in view.
- For a new kind of control use `Row::show` with the width that the control needs.
- The rows also work outside the window, for example in the side panel of an export dialog. Set `combo_width` and `slider_width` there to suit the panel.

`examples/gallery.rs` contains a complete window with three pages.
