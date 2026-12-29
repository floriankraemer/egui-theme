# egui-theme

A design system for desktop applications built with [egui](https://github.com/emilk/egui): themes, icons, widgets, a start screen, toasts and a complete settings window.
It was extracted from the screenshot tool [Ferroshot](https://github.com/floriankraemer/ferroshot-screenshot-utility), and applications that use it share one look and feel.

![Buttons, segmented control, switch, slider, swatches, rows and a toast](docs/screenshots/gallery-components.png)

![Settings window with search, pages and rows](docs/screenshots/settings.png)

## Contents

- 29 themes, with all further colours derived so that text and controls keep WCAG AA contrast in each of them
- 61 [Lucide](https://lucide.dev) icons, and support for your own
- Browser-style tabs with concave corners, fading titles, group lines and arrows when they overflow
- Buttons, split buttons, segmented controls, switches, sliders, swatches, menus, popovers, key chips, cards and progress marks
- Bars that drop their labels instead of clipping when the window gets narrow or a language is long
- A settings window with pages, search, dependent rows, shortcut editing and theme tiles
- Accessible names and roles, keyboard focus and tooltips on every control
- No built-in texts: the application passes its own, translated ones

## Usage

It needs `egui` 0.38 and Rust 1.100.

```toml
[dependencies]
egui-theme = { git = "https://github.com/floriankraemer/egui-theme", tag = "v0.2.0" }
```

Apply a theme when the application starts, and use the widgets like those of egui:

```rust
use egui_theme::icons::Icon;
use egui_theme::theme;
use egui_theme::widgets::{Button, Kind};

fn setup(ctx: &egui::Context) {
    theme::apply(ctx, &theme::resolve(theme::SYSTEM, ctx.system_theme()));
}

fn save_button(ui: &mut egui::Ui) -> bool {
    let button = Button::new("Save").icon(Icon::SAVE).kind(Kind::Primary);
    ui.add(button.shortcut("Ctrl+S")).clicked()
}
```

The gallery shows every component, a start screen and a settings window.
Its source is the best starting point for a new application:

```sh
cargo run --example gallery
```

## Documentation

- [Design system](docs/design-system.md): the complete specification of look and behaviour, also for other toolkits, with a CSS version
- [The settings window](docs/settings.md): how settings are organised, how every row looks and behaves, and how to build them
- [Themes](docs/themes.md): the file format, choosing a theme and adding your own

If a coding agent builds the application, point it at the design system page first.

## Development

`make check` runs all checks: formatting, clippy with complexity limits, tests, the coupling check and the dependency audit.

## License

GPL-3.0-only, see [LICENSE](LICENSE).
An application that uses this crate and is distributed must therefore be available under the GPL, version 3, too.
The icons are from Lucide under the ISC license, see [icons/LICENSE](icons/LICENSE).
