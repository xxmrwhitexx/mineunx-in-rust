//! The launcher's view of Horizon's design tokens (`crates/horizon-theme`, described in
//! `docs/design-system.md`): the night look (`horizon_theme::night`, a night sky or a dawn with
//! Horizon's violet) in Bricolage Grotesque, with Geist Mono for paths and codes (all bundled, SIL
//! Open Font License). Screens not rebuilt yet draw the Blocks parts in the night's colours.
//!
//! Mineunx in Rust: the player picks an accent and a background colour (default: green on gray),
//! and every other colour is derived from those two.
use gpui::{rgb, Hsla, WindowAppearance};
use horizon_launcher::backend::Appearance;
use horizon_launcher::themes::Accent;
use horizon_theme as tokens;
use std::sync::RwLock;
use std::time::Duration;

pub use tokens::night::{self, Night};
pub use tokens::{Step, CAPTION, DISPLAY, HEADING, LABEL, MICRO, TITLE, UI, WORDMARK};
pub const FONT: &str = night::FONT;
pub const DISPLAY_FONT: &str = night::DISPLAY_FONT;
pub const MONO: &str = tokens::MONO;
/// What the Blocks parts set in their pixel face (headings, navigation, buttons) until their
/// screens are rebuilt: the night's UI family.
pub const PIXEL: &str = night::FONT;

pub use tokens::{BLOCK_BEVEL as BEVEL, BLOCK_LIP as LIP};
/// Shapes and controls, shared with the game's menus and the website.
pub use tokens::{CONTROL_LARGE, DISABLED, FIELD, PRESSED, RISE, ROW, SEGMENT};

/// Blocks have square corners: these stay for the places that ask for a radius.
pub const RADIUS: f32 = 0.;
pub const RADIUS_PLATE: f32 = 0.;
/// Buttons are a little taller than the quiet look's, for their lip.
pub const CONTROL: f32 = 34.;
/// The top bar, and the sidebar of instances and servers.
pub const TOPBAR: f32 = 56.;
pub const SIDEBAR: f32 = 248.;
pub const PAGE_GUTTER: f32 = 32.;

/// Motion: short and eased out, never bouncy.
pub const QUICK: Duration = tokens::QUICK.duration();
pub const MOVE: Duration = tokens::MOVE.duration();
pub const ENTER: Duration = tokens::ENTER.duration();
pub const STAGGER: Duration = tokens::STAGGER;

/// The two colours the player chooses, as 0xRRGGBB.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Custom {
    pub accent: u32,
    pub background: u32,
}

/// Green on gray.
pub const DEFAULT_CUSTOM: Custom = Custom {
    accent: 0x3ddc84,
    background: 0x2b2d2f,
};

static CUSTOM: RwLock<Option<Custom>> = RwLock::new(None);

/// The colours in use: the player's, or green on gray.
pub fn custom_colors() -> Custom {
    CUSTOM
        .read()
        .ok()
        .and_then(|guard| *guard)
        .unwrap_or(DEFAULT_CUSTOM)
}

/// Use these colours from the next time the theme is built.
pub fn set_custom_colors(colors: Custom) {
    if let Ok(mut guard) = CUSTOM.write() {
        *guard = Some(colors);
    }
}

/// Go back to green on gray.
pub fn reset_custom_colors() {
    if let Ok(mut guard) = CUSTOM.write() {
        *guard = None;
    }
}

/// `RRGGBB` or `#RRGGBB` to 0xRRGGBB.
pub fn parse_hex(text: &str) -> Option<u32> {
    let digits = text.trim().trim_start_matches('#');
    if digits.len() != 6 {
        return None;
    }
    u32::from_str_radix(digits, 16).ok()
}

/// `a` towards `b` by `t` (0 to 1).
fn mix(a: u32, b: u32, t: f32) -> u32 {
    let channel = |shift: u32| {
        let (x, y) = ((a >> shift & 0xff) as f32, (b >> shift & 0xff) as f32);
        ((x * (1. - t) + y * t).round() as u32) << shift
    };
    channel(16) | channel(8) | channel(0)
}

fn luminance(hex: u32) -> f32 {
    let channel = |shift: u32| {
        let v = (hex >> shift & 0xff) as f32 / 255.;
        if v <= 0.03928 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(16) + 0.7152 * channel(8) + 0.0722 * channel(0)
}

/// White or near-black, whichever reads better on `on`.
fn readable(on: u32) -> u32 {
    if luminance(on) > 0.18 {
        0x101214
    } else {
        0xffffff
    }
}

/// Repaint the palette from the player's two colours.
fn apply_custom(p: &mut tokens::Blocks, colors: Custom) {
    let bg = colors.background;
    let ink = readable(bg);
    let shade = if ink == 0xffffff { 0x000000 } else { 0xffffff };
    p.page = bg;
    p.side = mix(bg, ink, 0.03);
    p.panel = mix(bg, ink, 0.06);
    p.raised = mix(bg, ink, 0.10);
    p.button = mix(bg, ink, 0.14);
    p.button_bevel = mix(bg, ink, 0.24);
    p.well = mix(bg, shade, 0.25);
    p.rule = mix(bg, ink, 0.18);
    p.bevel = mix(bg, ink, 0.16);
    p.lip = mix(bg, shade, 0.35);
    p.outline = mix(bg, ink, 0.30);
    p.ink = ink;
    p.ink_soft = mix(ink, bg, 0.25);
    p.muted = mix(ink, bg, 0.45);
    p.accent = colors.accent;
    p.face = colors.accent;
    p.face_bevel = mix(colors.accent, 0xffffff, 0.25);
    p.face_lip = mix(colors.accent, 0x000000, 0.35);
    p.on_face = readable(colors.accent);
    p.dark = ink == 0xffffff;
}

#[derive(Clone, Copy)]
pub struct Theme {
    /// The page behind everything the sky doesn't cover.
    pub page: Hsla,
    /// Hover plates, fields and the console: the raised panel colour.
    pub plate_soft: Hsla,
    /// Pressed plates, a switch that is off: the button colour.
    pub plate: Hsla,
    /// Dialogs and menus above the page: the panel colour.
    pub surface: Hsla,
    pub rule: Hsla,
    pub ink: Hsla,
    pub ink_soft: Hsla,
    pub muted: Hsla,
    pub accent: Hsla,
    pub on_accent: Hsla,
    pub danger: Hsla,
    pub success: Hsla,
    pub warn: Hsla,
    /// The blocky parts (`horizon_theme::Blocks`).
    pub side: Hsla,
    pub panel: Hsla,
    pub raised: Hsla,
    pub button: Hsla,
    pub button_bevel: Hsla,
    pub well: Hsla,
    pub bevel: Hsla,
    pub lip: Hsla,
    pub outline: Hsla,
    pub face: Hsla,
    pub face_bevel: Hsla,
    pub face_lip: Hsla,
    pub on_face: Hsla,
    /// The night look's own tokens (the sky, plates with their opacity), for rebuilt screens.
    pub night: Night,
    pub dark: bool,
}

fn c(hex: u32) -> Hsla {
    rgb(hex).into()
}

/// Whether the launcher is pinned dark (`Some(true)`) or light, or follows the system (`None`):
/// `HORIZON_LAUNCHER_APPEARANCE=light` or `dark` (for screenshots and tests), else the player's
/// choice in Settings.
pub fn pinned_dark(choice: Appearance) -> Option