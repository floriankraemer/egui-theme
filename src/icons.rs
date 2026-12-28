//! Icons, from Lucide (vendored in `icons/`). Each is rasterised once per size, white, and tinted when
//! drawn, so it follows the theme and stays sharp at any scale.

use egui::load::SizedTexture;
use egui::{
    Color32, ColorImage, Context, Id, Image, TextureHandle, TextureId, TextureOptions, vec2,
};
use resvg::{tiny_skia, usvg};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// A line icon on Lucide's 24 unit canvas.
///
/// The constants cover what most applications need. Add any other Lucide icon in your own crate:
///
/// ```ignore
/// pub const GAUGE: Icon = Icon::new("gauge", include_str!("../icons/gauge.svg"));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Icon {
    name: &'static str,
    svg: &'static str,
}

macro_rules! icons {
    ($($id:ident = $name:literal),* $(,)?) => {
        impl Icon {
            $(pub const $id: Self =
                Self::new($name, include_str!(concat!("../icons/", $name, ".svg")));)*

            /// Every icon that comes with this crate.
            pub const ALL: &'static [Self] = &[$(Self::$id),*];
        }
    };
}

icons! {
    CAMERA = "camera",
    SAVE = "save",
    SAVE_AS = "file-down",
    COPY = "copy",
    COPY_PATH = "link",
    OPEN_FOLDER = "folder-open",
    OPEN_WITH = "external-link",
    SETTINGS = "settings",
    DISCARD = "trash",
    SELECT = "mouse-pointer-2",
    PEN = "pencil",
    HIGHLIGHTER = "highlighter",
    LINE = "minus",
    ARROW = "arrow-up-right",
    RECT = "square",
    ELLIPSE = "circle",
    TEXT = "type",
    MARKER = "hash",
    BLUR = "droplet",
    PIXELATE = "grid-3x3",
    CROP = "crop",
    UNDO = "undo-2",
    REDO = "redo-2",
    FIT = "maximize",
    ZOOM_IN = "zoom-in",
    ZOOM_OUT = "zoom-out",
    APPLY = "check",
    CANCEL = "x",
    REVERT = "rotate-ccw",
    REFRESH = "refresh-cw",
    VIDEO = "video",
    OPTIONS = "sliders-horizontal",
    TIMER = "timer",
    ON_CLICK = "mouse-pointer-click",
    MORE = "ellipsis",
    CHEVRON_DOWN = "chevron-down",
    CHEVRON_UP = "chevron-up",
    CHEVRON_LEFT = "chevron-left",
    CHEVRON_RIGHT = "chevron-right",
    FULL_SCREEN = "fullscreen",
    MONITOR = "monitor",
    APP_WINDOW = "app-window",
    WINDOW_POINTER = "square-mouse-pointer",
    REGION = "square-dashed",
    RECORD_DOT = "circle-dot",
    FILM = "film",
    PALETTE = "palette",
    LOADING = "loader-circle",
    PAUSE = "pause",
    PLAY = "play",
    STOP_CIRCLE = "circle-stop",
    KEYBOARD = "keyboard",
    INFO = "info",
    WARNING = "triangle-alert",
    ERROR = "circle-alert",
    SUCCESS = "circle-check",
    MIC = "mic",
    VOLUME = "volume-2",
    POWER = "power",
    HISTORY = "history",
    SEARCH = "search",
}

impl Icon {
    /// `svg` is the text of a Lucide file: 24 units wide and high, stroked in `currentColor`.
    pub const fn new(name: &'static str, svg: &'static str) -> Self {
        Self { name, svg }
    }

    /// The Lucide name.
    pub fn name(self) -> &'static str {
        self.name
    }
}

/// The icon `size_pt` points wide, sharp at the current pixel density. It is white: tint it with the
/// colour of the text beside it.
pub fn image(ctx: &Context, icon: Icon, size_pt: f32) -> Image<'static> {
    let px = (size_pt * ctx.pixels_per_point()).round().max(1.0) as u32;
    let id = textures(ctx).get(ctx, icon, px);
    Image::from_texture(SizedTexture::new(id, vec2(size_pt, size_pt)))
}

/// The rasterised icons live in the egui context, so every view shares one set.
#[derive(Clone, Default)]
struct Textures(Arc<Mutex<HashMap<(Icon, u32), TextureHandle>>>);

fn textures(ctx: &Context) -> Textures {
    let key = Id::unique("egui-theme-icon-textures");
    ctx.data_mut(|data| {
        data.get_temp_mut_or_insert_with(key, Textures::default)
            .clone()
    })
}

impl Textures {
    fn get(&self, ctx: &Context, icon: Icon, px: u32) -> TextureId {
        let mut cache = self
            .0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        cache
            .entry((icon, px))
            .or_insert_with(|| load(ctx, icon, px))
            .id()
    }
}

fn load(ctx: &Context, icon: Icon, px: u32) -> TextureHandle {
    let image = rasterise(icon.svg, px).unwrap_or_else(|err| {
        log::warn!("icon {} cannot be rendered: {err}", icon.name);
        ColorImage::filled([1, 1], Color32::TRANSPARENT)
    });
    let name = format!("icon:{}:{px}", icon.name);
    ctx.load_texture(name, image, TextureOptions::LINEAR)
}

/// Scales the drawing to `px` before rasterising, so its strokes are anti-aliased at the final size.
fn rasterise(svg: &str, px: u32) -> Result<ColorImage, usvg::Error> {
    let white = svg.replace("currentColor", "#fff");
    let tree = usvg::Tree::from_str(&white, &usvg::Options::default())?;
    let mut pixmap = tiny_skia::Pixmap::new(px, px).ok_or(usvg::Error::InvalidSize)?;
    let scale = px as f32 / tree.size().width().max(tree.size().height());
    let transform = tiny_skia::Transform::from_scale(scale, scale);
    resvg::render(&tree, transform, &mut pixmap.as_mut());
    let size = [px as usize, px as usize];
    Ok(ColorImage::from_rgba_premultiplied(size, pixmap.data()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn every_icon_rasterises_to_visible_pixels() {
        for icon in Icon::ALL {
            let image = rasterise(icon.svg, 24).unwrap();
            assert_eq!(image.pixels().len(), 24 * 24);
            assert!(image.pixels().iter().any(|p| p.a() != 0), "{}", icon.name());
        }
    }

    #[test]
    fn every_icon_file_has_one_constant() {
        let names: HashSet<_> = Icon::ALL.iter().map(|icon| icon.name()).collect();
        assert_eq!(names.len(), Icon::ALL.len());
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/icons");
        let files = std::fs::read_dir(dir).unwrap().flatten();
        let files = files.filter(|file| file.path().extension().is_some_and(|e| e == "svg"));
        assert_eq!(files.count(), names.len());
    }

    #[test]
    fn an_icon_is_rasterised_once_per_size() {
        let ctx = Context::default();
        let cache = textures(&ctx);
        let first = cache.get(&ctx, Icon::PEN, 20);
        assert_eq!(textures(&ctx).get(&ctx, Icon::PEN, 20), first);
        assert_ne!(cache.get(&ctx, Icon::PEN, 40), first);
        ctx.run_ui(egui::RawInput::default(), |_| {})
            .textures_delta
            .clear();
    }

    #[test]
    fn a_broken_icon_is_blank_instead_of_a_panic() {
        assert!(rasterise("not an svg", 16).is_err());
        let ctx = Context::default();
        let _ = image(&ctx, Icon::new("broken", "not an svg"), 16.0);
    }
}
