# Themes

A theme is a TOML file with a name, a base and twelve colours.
The files are in `themes/` and are embedded in the crate.

```toml
name = "Dark"            # shown to the user
base = "dark"            # "dark" or "light": the egui visuals the palette is laid over
bg = "#1B1D23"           # canvas, page, text fields
panel = "#23262E"        # bars, cards, popovers
panel_hi = "#2D313B"     # buttons, hovered rows
border = "#3A3F4B"       # quiet outlines
text = "#D8DEE9"
dim = "#8A93A6"          # secondary text
accent = "#38BDF8"       # selection, focus, primary action
error = "#F87171"
faint = "#20232A"        # striped rows
separator = "#2F333D"    # thin lines
selection_bg = "#2B4C63" # selected items
selection_text = "#F1F5F9"
```

Colours are `#RRGGBB`.
All other colours, such as those for hovered buttons and for text on the accent, are [derived](design-system.md#deriving-the-tokens), so that every theme is readable.
A theme file cannot set them.

## Choosing a theme

| Call | Result |
| --- | --- |
| `theme::resolve(id, ctx.system_theme())` | The theme for a stored id. `system` follows the operating system and gives `dark` or `light` |
| `theme::find(id)` | The built-in theme with this id, or `dark` when there is none |
| `theme::all()` | Every built-in theme |
| `theme::parse(id, toml)` | A theme from a file of your own. A malformed colour makes the whole theme invalid |
| `theme::apply(ctx, &theme)` | Makes it the look of the application |

Store the id, not the colours.
Call `apply` at the start, when the user picks another theme, and when `ctx.system_theme()` changes while the stored id is `system`.

`settings::theme_tiles` lets the user pick one, see [The settings window](settings.md#themes).

## Adding a theme to the crate

1. Put a file into `themes/`. Its name without `.toml` is the id.
2. List it in `BUILTIN` in `src/theme.rs`. A test fails when a file is missing there.
3. Run the tests. They check the contrast of every theme.
4. Add its row to the [appendix of the design system](design-system.md#appendix-all-palettes).

## Giving a product its own brand

Write a theme file in the application, load it with `theme::parse`, and offer it with `ThemeChoice::of` in front of the others.
Usually it is enough to take `dark` and `light` and change `accent`, `selection_bg` and `selection_text`.
