//! A design system for egui applications: a calm, flat interface with one accent colour.
//!
//! * [`theme`]: 29 palettes, the readable colours derived from them, and the metrics.
//! * [`icons`]: Lucide icons that follow the theme.
//! * [`widgets`]: buttons, switches, sliders, menus, cards and what else a view is built from.
//! * [`settings`]: the whole settings window: side bar, search, group boxes, rows and theme tiles.
//! * [`toast`]: messages about what just happened.
//! * [`fonts`]: system fonts for Chinese and Japanese.
//!
//! No text is built in: every label comes from the application, so it can be translated.
//! `docs/design-system.md` describes how to compose screens from these parts.

/// Keeps the examples in the documentation compiling.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
#[doc = include_str!("../docs/settings.md")]
struct Documentation;

pub mod fonts;
pub mod icons;
pub mod settings;
pub mod theme;
pub mod toast;
pub mod widgets;
