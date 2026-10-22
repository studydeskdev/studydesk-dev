//! The design system: colour themes, type, shape and the egui visuals made
//! from them. The look follows Apple and Vercel: quiet greys, hairline
//! borders, one blue accent, and almost no shadow. The person picks a theme
//! in Settings, or lets it follow the system's light or dark mode; every
//! colour is read from the chosen palette.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use egui::{Color32, CornerRadius, FontFamily, FontId, Frame, Margin, Stroke, Visuals};
use fastframe_fonts::Weight;

const fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

/// The colours of one theme. Read them with [`palette`].
#[derive(Clone, Copy, Debug)]
pub struct Palette {
    /// Whether egui's dark visuals are the base.
    pub dark: bool,
    /// The page background.
    pub background: Color32,
    /// The top bar, dialogs and raised controls.
    pub surface: Color32,
    /// Cards on the sheet.
    pub card: Color32,
    /// Input fields.
    pub field: Color32,
    /// Outlines and dividers.
    pub outline: Color32,
    /// The main accent.
    pub accent: Color32,
    /// Tonal container behind the accent.
    pub accent_soft: Color32,
    /// Text on the accent containers.
    pub accent_deep: Color32,
    /// The accent container while it is pressed.
    pub pressed: Color32,
    /// Text on a solid accent fill.
    pub on_accent: Color32,
    /// Body text.
    pub ink: Color32,
    /// Secondary text.
    pub ink_soft: Color32,
    /// Breaks, success and money left over.
    pub free: Color32,
    /// Errors.
    pub danger: Color32,
    /// Warnings.
    pub warn: Color32,
    /// The base colour of the drop shadows.
    pub shadow: Color32,
}

/// A named theme, as listed in Settings.
pub struct Theme {
    pub id: &'static str,
    pub name: &'static str,
    pub palette: Palette,
}

/// White and near-black greys with Apple's blue, after Vercel's Geist.
const STUDYDESK_LIGHT: Palette = Palette {
    dark: false,
    background: rgb(0xFAFAFA),
    surface: rgb(0xFFFFFF),
    card: rgb(0xFFFFFF),
    field: rgb(0xFFFFFF),
    outline: rgb(0xEAEAEA),
    accent: rgb(0x0071E3),
    accent_soft: rgb(0xE8F1FD),
    accent_deep: rgb(0x0058B0),
    pressed: rgb(0xD3E5FB),
    on_accent: rgb(0xFFFFFF),
    ink: rgb(0x171717),
    ink_soft: rgb(0x666666),
    free: rgb(0x1F9D55),
    danger: rgb(0xE5484D),
    warn: rgb(0xD98E04),
    shadow: rgb(0x000000),
};

/// Black with soft greys and Apple's dark-mode blue.
const STUDYDESK_DARK: Palette = Palette {
    dark: true,
    background: rgb(0x000000),
    surface: rgb(0x0A0A0A),
    card: rgb(0x0A0A0A),
    field: rgb(0x111111),
    outline: rgb(0x262626),
    accent: rgb(0x0A84FF),
    accent_soft: rgb(0x0B2140),
    accent_deep: rgb(0x52A8FF),
    pressed: rgb(0x123461),
    on_accent: rgb(0xFFFFFF),
    ink: rgb(0xEDEDED),
    ink_soft: rgb(0xA1A1A1),
    free: rgb(0x30D158),
    danger: rgb(0xFF6369),
    warn: rgb(0xFFB224),
    shadow: rgb(0x000000),
};

/// Soft pink and beige: the original look.
const ROSE: Palette = Palette {
    dark: false,
    background: rgb(0xF5E9E2),
    surface: rgb(0xFFFBF8),
    card: rgb(0xFBF1EE),
    field: rgb(0xFFF8F5),
    outline: rgb(0xE6D3CB),
    accent: rgb(0xC46A84),
    accent_soft: rgb(0xF7DAE2),
    accent_deep: rgb(0x6E2F45),
    pressed: rgb(0xEFC3D1),
    on_accent: rgb(0xFFFFFF),
    ink: rgb(0x4A373D),
    ink_soft: rgb(0x8C7880),
    free: rgb(0x9CC4A6),
    danger: rgb(0xB0474F),
    warn: rgb(0xB7793F),
    shadow: rgb(0x6E3C4B),
};

/// Gruvbox dark, with its warm yellow accent.
const GRUVBOX_DARK: Palette = Palette {
    dark: true,
    background: rgb(0x1D2021),
    surface: rgb(0x282828),
    card: rgb(0x32302F),
    field: rgb(0x1D2021),
    outline: rgb(0x504945),
    accent: rgb(0xFABD2F),
    accent_soft: rgb(0x3C3836),
    accent_deep: rgb(0xFBF1C7),
    pressed: rgb(0x504945),
    on_accent: rgb(0x282828),
    ink: rgb(0xEBDBB2),
    ink_soft: rgb(0xA89984),
    free: rgb(0xB8BB26),
    danger: rgb(0xFB4934),
    warn: rgb(0xFE8019),
    shadow: rgb(0x000000),
};

/// Gruvbox light, with its dark yellow accent.
const GRUVBOX_LIGHT: Palette = Palette {
    dark: false,
    background: rgb(0xEBDBB2),
    surface: rgb(0xFBF1C7),
    card: rgb(0xF2E5BC),
    field: rgb(0xF9F5D7),
    outline: rgb(0xD5C4A1),
    accent: rgb(0xB57614),
    accent_soft: rgb(0xF2E5BC),
    accent_deep: rgb(0x3C3836),
    pressed: rgb(0xD5C4A1),
    on_accent: rgb(0xFBF1C7),
    ink: rgb(0x3C3836),
    ink_soft: rgb(0x7C6F64),
    free: rgb(0x79740E),
    danger: rgb(0x9D0006),
    warn: rgb(0xAF3A03),
    shadow: rgb(0x3C3836),
};

/// Coffee and caramel: warm browns, like a café at night.
const COCOA: Palette = Palette {
    dark: true,
    background: rgb(0x1E1916),
    surface: rgb(0x26201C),
    card: rgb(0x2E2723),
    field: rgb(0x1E1916),
    outline: rgb(0x443A33),
    accent: rgb(0xD9A27A),
    accent_soft: rgb(0x4A3628),
    accent_deep: rgb(0xF2D3B8),
    pressed: rgb(0x5A4436),
    on_accent: rgb(0x26201C),
    ink: rgb(0xEADBC8),
    ink_soft: rgb(0xA8968A),
    free: rgb(0x9DB48A),
    danger: rgb(0xD9736C),
    warn: rgb(0xE0A458),
    shadow: rgb(0x000000),
};

/// Catppuccin Mocha: soft pastels on a deep blue-grey, with a mauve accent.
const CATPPUCCIN_MOCHA: Palette = Palette {
    dark: true,
    background: rgb(0x181825),
    surface: rgb(0x1E1E2E),
    card: rgb(0x272739),
    field: rgb(0x181825),
    outline: rgb(0x45475A),
    accent: rgb(0xCBA6F7),
    accent_soft: rgb(0x39334F),
    accent_deep: rgb(0xF5C2E7),
    pressed: rgb(0x45475A),
    on_accent: rgb(0x1E1E2E),
    ink: rgb(0xCDD6F4),
    ink_soft: rgb(0xA6ADC8),
    free: rgb(0xA6E3A1),
    danger: rgb(0xF38BA8),
    warn: rgb(0xFAB387),
    shadow: rgb(0x000000),
};

/// Rosé Pine: muted purples with a dusty rose accent.
const ROSE_PINE: Palette = Palette {
    dark: true,
    background: rgb(0x191724),
    surface: rgb(0x1F1D2E),
    card: rgb(0x26233A),
    field: rgb(0x191724),
    outline: rgb(0x403D52),
    accent: rgb(0xEBBCBA),
    accent_soft: rgb(0x3B2F3D),
    accent_deep: rgb(0xF4DAD8),
    pressed: rgb(0x524F67),
    on_accent: rgb(0x191724),
    ink: rgb(0xE0DEF4),
    ink_soft: rgb(0x908CAA),
    free: rgb(0x9CCFD8),
    danger: rgb(0xEB6F92),
    warn: rgb(0xF6C177),
    shadow: rgb(0x000000),
};

/// Everforest dark: mossy greens and soft earth tones.
const EVERFOREST: Palette = Palette {
    dark: true,
    background: rgb(0x232A2E),
    surface: rgb(0x2D353B),
    card: rgb(0x343F44),
    field: rgb(0x232A2E),
    outline: rgb(0x475258),
    accent: rgb(0xA7C080),
    accent_soft: rgb(0x425047),
    accent_deep: rgb(0xC9D9A6),
    pressed: rgb(0x4F585E),
    on_accent: rgb(0x2D353B),
    ink: rgb(0xD3C6AA),
    ink_soft: rgb(0x9DA9A0),
    free: rgb(0x83C092),
    danger: rgb(0xE67E80),
    warn: rgb(0xE69875),
    shadow: rgb(0x000000),
};

/// Kanagawa: ink-wash navy with an old-paper yellow accent.
const KANAGAWA: Palette = Palette {
    dark: true,
    background: rgb(0x16161D),
    surface: rgb(0x1F1F28),
    card: rgb(0x2A2A37),
    field: rgb(0x16161D),
    outline: rgb(0x363646),
    accent: rgb(0xE6C384),
    accent_soft: rgb(0x3B3528),
    accent_deep: rgb(0xF0D9A8),
    pressed: rgb(0x54546D),
    on_accent: rgb(0x1F1F28),
    ink: rgb(0xDCD7BA),
    ink_soft: rgb(0x938AA9),
    free: rgb(0x98BB6C),
    danger: rgb(0xE46876),
    warn: rgb(0xFFA066),
    shadow: rgb(0x000000),
};

pub static THEMES: [Theme; 10] = [
    Theme {
        id: "studydesk-light",
        name: "Studydesk light",
        palette: STUDYDESK_LIGHT,
    },
    Theme {
        id: "studydesk-dark",
        name: "Studydesk dark",
        palette: STUDYDESK_DARK,
    },
    Theme {
        id: "rose",
        name: "Rose",
        palette: ROSE,
    },
    Theme {
        id: "cocoa",
        name: "Cocoa",
        palette: COCOA,
    },
    Theme {
        id: "catppuccin-mocha",
        name: "Catppuccin Mocha",
        palette: CATPPUCCIN_MOCHA,
    },
    Theme {
        id: "rose-pine",
        name: "Rosé Pine",
        palette: ROSE_PINE,
    },
    Theme {
        id: "everforest",
        name: "Everforest",
        palette: EVERFOREST,
    },
    Theme {
        id: "kanagawa",
        name: "Kanagawa",
        palette: KANAGAWA,
    },
    Theme {
        id: "gruvbox-dark",
        name: "Gruvbox dark",
        palette: GRUVBOX_DARK,
    },
    Theme {
        id: "gruvbox-light",
        name: "Gruvbox light",
        palette: GRUVBOX_LIGHT,
    },
];

/// Index into [`THEMES`] of the chosen theme.
static CURRENT: AtomicUsize = AtomicUsize::new(LIGHT);
/// Whether the theme follows the system: Studydesk light or dark to match.
static FOLLOW_SYSTEM: AtomicBool = AtomicBool::new(true);

const LIGHT: usize = 0;
const DARK: usize = 1;

/// The id stored when the theme follows the system.
pub const SYSTEM: &str = "system";

/// How long switching themes takes, in seconds.
const FADE: f64 = 0.45;

/// The colours on screen: the chosen palette, or a blend while fading to it.
static SHOWN: Mutex<Palette> = Mutex::new(STUDYDESK_LIGHT);
/// The palette a fade started from, and when, in egui time.
static FADING: Mutex<Option<(Palette, f64)>> = Mutex::new(None);

impl Palette {
    /// The colours `t` of the way from this palette to `to`.
    fn blend(&self, to: &Palette, t: f32) -> Palette {
        let mix = |a: Color32, b: Color32| crate::motion::mix(a, b, t);
        Palette {
            dark: if t < 0.5 { self.dark } else { to.dark },
            background: mix(self.background, to.background),
            surface: mix(self.surface, to.surface),
            card: mix(self.card, to.card),
            field: mix(self.field, to.field),
            outline: mix(self.outline, to.outline),
            accent: mix(self.accent, to.accent),
            accent_soft: mix(self.accent_soft, to.accent_soft),
            accent_deep: mix(self.accent_deep, to.accent_deep),
            pressed: mix(self.pressed, to.pressed),
            on_accent: mix(self.on_accent, to.on_accent),
            ink: mix(self.ink, to.ink),
            ink_soft: mix(self.ink_soft, to.ink_soft),
            free: mix(self.free, to.free),
            danger: mix(self.danger, to.danger),
            warn: mix(self.warn, to.warn),
            shadow: mix(self.shadow, to.shadow),
        }
    }
}

/// The theme in use. While following the system, the light or dark one.
pub fn current() -> &'static Theme {
    &THEMES[CURRENT.load(Ordering::Relaxed)]
}

/// The id to show and store for the choice: [`SYSTEM`] while following the
/// system, otherwise the theme's own.
pub fn chosen_id() -> &'static str {
    if FOLLOW_SYSTEM.load(Ordering::Relaxed) {
        SYSTEM
    } else {
        current().id
    }
}

/// The colours on screen.
pub fn palette() -> Palette {
    SHOWN.lock().map_or(current().palette, |shown| *shown)
}

fn show(palette: Palette) {
    if let Ok(mut shown) = SHOWN.lock() {
        *shown = palette;
    }
}

fn position(id: &str) -> Option<usize> {
    THEMES.iter().position(|theme| theme.id == id)
}

/// The light or dark Studydesk theme, whichever the system asks for.
fn system_index(ctx: Option<&egui::Context>) -> usize {
    match ctx.and_then(egui::Context::system_theme) {
        Some(egui::Theme::Dark) => DARK,
        _ => LIGHT,
    }
}

/// Makes the theme with this id the one in use, at once. [`SYSTEM`] follows
/// the system; unknown ids are ignored.
pub fn select(id: &str) {
    if id == SYSTEM {
        FOLLOW_SYSTEM.store(true, Ordering::Relaxed);
    } else if let Some(index) = position(id) {
        FOLLOW_SYSTEM.store(false, Ordering::Relaxed);
        CURRENT.store(index, Ordering::Relaxed);
        show(THEMES[index].palette);
    }
}

/// Fades from the colours on screen to the theme with this id.
pub fn fade_to(ctx: &egui::Context, id: &str) {
    let index = if id == SYSTEM {
        FOLLOW_SYSTEM.store(true, Ordering::Relaxed);
        system_index(Some(ctx))
    } else {
        let Some(index) = position(id) else {
            return;
        };
        FOLLOW_SYSTEM.store(false, Ordering::Relaxed);
        index
    };
    start_fade(ctx, index);
}

fn start_fade(ctx: &egui::Context, index: usize) {
    let from = palette();
    CURRENT.store(index, Ordering::Relaxed);
    if let Ok(mut fading) = FADING.lock() {
        *fading = Some((from, ctx.input(|input| input.time)));
    }
    ctx.request_repaint();
}

/// Follows the system's light or dark mode, and moves a fade forward. Call
/// once per frame, before drawing.
pub fn animate(ctx: &egui::Context) {
    if FOLLOW_SYSTEM.load(Ordering::Relaxed) {
        let wanted = system_index(Some(ctx));
        if wanted != CURRENT.load(Ordering::Relaxed) {
            start_fade(ctx, wanted);
        }
    }
    let Some((from, start)) = FADING.lock().ok().and_then(|fading| *fading) else {
        return;
    };
    let t = ((ctx.input(|input| input.time) - start) / FADE) as f32;
    let to = current().palette;
    if t >= 1.0 {
        if let Ok(mut fading) = FADING.lock() {
            *fading = None;
        }
        show(to);
    } else {
        show(from.blend(&to, crate::motion::ease_in_out(t)));
        ctx.request_repaint();
    }
    set_visuals(ctx);
}

/// Colours for classes and subjects: Apple's system colours, which read on
/// light and dark alike.
pub const PALETTE: [Color32; 6] = [
    rgb(0x0A84FF),
    rgb(0x30B158),
    rgb(0xFF9F0A),
    rgb(0xBF5AF2),
    rgb(0xFF375F),
    rgb(0x40C8E0),
];
/// The same palette as hex, for storing a class colour.
pub const PALETTE_HEX: [&str; 6] = [
    "#0A84FF", "#30B158", "#FF9F0A", "#BF5AF2", "#FF375F", "#40C8E0",
];

// ----- type -----

/// Geist, Vercel's interface face, and Geist Mono for figures that count.
/// SIL Open Font License 1.1: the licence ships beside them as
/// `assets/fonts/Geist-OFL.txt`.
const GEIST: &[u8] = include_bytes!("../../../assets/fonts/Geist.ttf");
const GEIST_MONO: &[u8] = include_bytes!("../../../assets/fonts/GeistMono.ttf");
const MONO_NAME: &str = "geist-mono";

/// Geist Mono as egui's monospace face, for `FontSetup::monospace`.
pub fn geist_mono() -> fastframe_fonts::Monospace {
    fastframe_fonts::Monospace::Font {
        name: MONO_NAME.to_owned(),
        data: std::sync::Arc::new(egui::FontData::from_static(GEIST_MONO)),
    }
}

/// Draws every interface weight with Geist instead of Inter.
pub fn geist_fonts(fonts: &mut egui::FontDefinitions) {
    for weight in Weight::ALL {
        if !fonts.font_data.contains_key(weight.name()) {
            continue;
        }
        let mut face = egui::FontData::from_static(GEIST);
        face.tweak.coords = egui::epaint::text::VariationCoords::new([(b"wght", weight.value())]);
        fonts
            .font_data
            .insert(weight.name().to_owned(), std::sync::Arc::new(face));
    }
}

/// Geist at `size` in a weight: medium for labels, semibold for titles.
pub fn font(weight: Weight, size: f32) -> FontId {
    weight.font_id(size)
}

/// Geist Mono at `size`, for times, money and the timer: its figures all
/// have the same width, so counting never shifts the text.
pub fn mono(size: f32) -> FontId {
    FontId::new(size, FontFamily::Monospace)
}

// ----- shape -----

/// Cards and dialogs.
pub const RADIUS: u8 = 12;
/// Buttons, fields and rows.
pub const RADIUS_SMALL: u8 = 8;

pub fn apply(ctx: &egui::Context) {
    if FOLLOW_SYSTEM.load(Ordering::Relaxed) {
        let index = system_index(Some(ctx));
        CURRENT.store(index, Ordering::Relaxed);
        show(THEMES[index].palette);
    }
    set_visuals(ctx);
    ctx.all_styles_mut(|style| {
        use egui::TextStyle;
        style.text_styles = [
            (TextStyle::Small, FontId::proportional(12.0)),
            (TextStyle::Body, FontId::proportional(14.0)),
            (TextStyle::Button, FontId::proportional(14.0)),
            (TextStyle::Heading, font(Weight::SemiBold, 20.0)),
            (TextStyle::Monospace, mono(13.0)),
        ]
        .into();
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.button_padding = egui::vec2(12.0, 6.0);
        style.spacing.interact_size.y = 32.0;
        style.spacing.window_margin = Margin::same(20);
        style.scroll_animation =
            egui::style::ScrollAnimation::new(2200.0, egui::Rangef::new(0.18, 0.45));
    });
}

/// Hands the colours on screen to egui.
fn set_visuals(ctx: &egui::Context) {
    let palette = palette();
    let (preference, theme, base) = if palette.dark {
        (
            egui::ThemePreference::Dark,
            egui::Theme::Dark,
            Visuals::dark(),
        )
    } else {
        (
            egui::ThemePreference::Light,
            egui::Theme::Light,
            Visuals::light(),
        )
    };
    ctx.set_theme(preference);
    ctx.set_visuals_of(theme, visuals(&palette, base));
}

fn visuals(palette: &Palette, mut visuals: Visuals) -> Visuals {
    let radius = CornerRadius::same(RADIUS_SMALL);
    let hover = hover_fill_of(palette);

    visuals.override_text_color = Some(palette.ink);
    visuals.window_fill = palette.surface;
    visuals.window_stroke = Stroke::new(1.0, palette.outline);
    visuals.window_shadow = shadow(palette, 8, 32, if palette.dark { 160 } else { 28 });
    visuals.popup_shadow = shadow(palette, 4, 16, if palette.dark { 140 } else { 22 });
    visuals.panel_fill = palette.background;
    visuals.extreme_bg_color = palette.field;
    visuals.faint_bg_color = palette.card;
    visuals.code_bg_color = hover;
    visuals.hyperlink_color = palette.accent;
    visuals.warn_fg_color = palette.warn;
    visuals.error_fg_color = palette.danger;
    visuals.selection.bg_fill = palette.accent.gamma_multiply(0.22);
    visuals.selection.stroke = Stroke::new(1.0, palette.accent);
    visuals.text_cursor.stroke = Stroke::new(1.5, palette.accent);
    visuals.window_corner_radius = CornerRadius::same(RADIUS);
    visuals.menu_corner_radius = CornerRadius::same(RADIUS_SMALL);

    let widgets = &mut visuals.widgets;
    widgets.noninteractive.bg_fill = palette.card;
    widgets.noninteractive.weak_bg_fill = palette.card;
    widgets.noninteractive.bg_stroke = Stroke::new(1.0, palette.outline);
    widgets.noninteractive.fg_stroke = Stroke::new(1.0, palette.ink);
    widgets.noninteractive.corner_radius = radius;

    // Controls at rest: the field colour with a hairline, like a Geist input.
    widgets.inactive.bg_fill = palette.field;
    widgets.inactive.weak_bg_fill = palette.field;
    widgets.inactive.bg_stroke = Stroke::new(1.0, palette.outline);
    widgets.inactive.fg_stroke = Stroke::new(1.0, palette.ink);
    widgets.inactive.corner_radius = radius;
    widgets.inactive.expansion = 0.0;

    widgets.hovered.bg_fill = crate::motion::mix(palette.field, palette.ink, 0.05);
    widgets.hovered.weak_bg_fill = crate::motion::mix(palette.field, palette.ink, 0.05);
    widgets.hovered.bg_stroke = Stroke::new(1.0, palette.ink_soft.gamma_multiply(0.6));
    widgets.hovered.fg_stroke = Stroke::new(1.0, palette.ink);
    widgets.hovered.corner_radius = radius;
    widgets.hovered.expansion = 0.0;

    widgets.active.bg_fill = crate::motion::mix(palette.field, palette.ink, 0.1);
    widgets.active.weak_bg_fill = crate::motion::mix(palette.field, palette.ink, 0.1);
    widgets.active.bg_stroke = Stroke::new(1.0, palette.ink_soft);
    widgets.active.fg_stroke = Stroke::new(1.0, palette.ink);
    widgets.active.corner_radius = radius;
    widgets.active.expansion = 0.0;

    widgets.open = widgets.hovered;
    // egui fills the focused window's title bar with this; keep dialogs one
    // plain surface, as in Geist.
    widgets.open.weak_bg_fill = palette.surface;
    visuals
}

/// A faint wash of the text colour: the hover and pressed layer on any
/// background, in every theme.
pub fn hover_fill() -> Color32 {
    hover_fill_of(&palette())
}

fn hover_fill_of(palette: &Palette) -> Color32 {
    crate::motion::mix(palette.background, palette.ink, 0.06)
}

/// A card: the card colour, a hairline outline and the barest lift.
pub fn card() -> Frame {
    let palette = palette();
    Frame::NONE
        .shadow(shadow(&palette, 1, 2, if palette.dark { 0 } else { 10 }))
        .fill(palette.card)
        .stroke(Stroke::new(1.0, palette.outline))
        .corner_radius(RADIUS)
        .inner_margin(Margin::same(20))
}

fn shadow(palette: &Palette, offset: i8, blur: u8, alpha: u8) -> egui::epaint::Shadow {
    let base = palette.shadow;
    egui::epaint::Shadow {
        offset: [0, offset],
        blur,
        spread: 0,
        color: Color32::from_rgba_unmultiplied(base.r(), base.g(), base.b(), alpha),
    }
}

pub fn muted(text: impl Into<String>) -> egui::RichText {
    egui::RichText::new(text).color(palette().ink_soft)
}

/// A row of colour swatches to pick from. Returns true when one is chosen.
/// The chosen one gets a ring.
pub fn swatches(ui: &mut egui::Ui, chosen: &mut String) -> bool {
    let mut changed = false;
    let ink = palette().ink;
    ui.horizontal(|ui| {
        for (index, (colour, hex)) in PALETTE.iter().zip(PALETTE_HEX).enumerate() {
            let selected = chosen.eq_ignore_ascii_case(hex);
            let (rect, response) =
                ui.allocate_exact_size(egui::vec2(24.0, 24.0), egui::Sense::click());
            let ring = crate::motion::tween(
                ui,
                egui::Id::new(("studydesk.swatch", index)),
                f32::from(u8::from(selected)),
                0.2,
                crate::motion::ease_out,
            );
            let hover = crate::motion::tween(
                ui,
                response.id.with("hover"),
                f32::from(u8::from(response.hovered())),
                0.15,
                crate::motion::ease_out,
            );
            ui.painter()
                .circle_filled(rect.center(), 9.0 + hover, *colour);
            if ring > 0.01 {
                ui.painter().circle_stroke(
                    rect.center(),
                    11.5,
                    Stroke::new(1.5, ink.gamma_multiply(ring)),
                );
            }
            if response.clicked() {
                *chosen = hex.to_string();
                changed = true;
            }
        }
    });
    changed
}

/// Parses `#rrggbb`, with grey for anything else.
pub fn colour_from_hex(hex: &str) -> Color32 {
    let digits = hex.trim_start_matches('#');
    let channel = |range: std::ops::Range<usize>| {
        digits
            .get(range)
            .and_then(|pair| u8::from_str_radix(pair, 16).ok())
    };
    match (channel(0..2), channel(2..4), channel(4..6)) {
        (Some(r), Some(g), Some(b)) => Color32::from_rgb(r, g, b),
        _ => Color32::GRAY,
    }
}
