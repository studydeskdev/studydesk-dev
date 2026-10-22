//! Colour themes with Material-style surfaces: a tonal palette, rounded
//! containers with an outline, and state layers on hover. The user picks one
//! in Settings; every colour is read from the chosen palette.

use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use egui::{Color32, CornerRadius, Frame, Margin, Stroke, Visuals};

const fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

/// The colours of one theme. Read them with [`palette`].
#[derive(Clone, Copy, Debug)]
pub struct Palette {
    /// Whether egui's dark visuals are the base.
    pub dark: bool,
    /// The window background, behind the tabs.
    pub background: Color32,
    /// The content sheet the selected tab merges into.
    pub surface: Color32,
    /// Cards on the sheet.
    pub card: Color32,
    /// Input fields and the unselected tab hover.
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
    /// Shared free time.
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

pub static THEMES: [Theme; 8] = [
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
static CURRENT: AtomicUsize = AtomicUsize::new(0);

/// How long switching themes takes, in seconds.
const FADE: f64 = 0.45;

/// The colours on screen: the chosen palette, or a blend while fading to it.
static SHOWN: Mutex<Palette> = Mutex::new(ROSE);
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

/// The chosen theme.
pub fn current() -> &'static Theme {
    &THEMES[CURRENT.load(Ordering::Relaxed)]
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

/// Makes the theme with this id the one in use, at once. Unknown ids are
/// ignored.
pub fn select(id: &str) {
    if let Some(index) = position(id) {
        CURRENT.store(index, Ordering::Relaxed);
        show(THEMES[index].palette);
    }
}

/// Fades from the colours on screen to the theme with this id.
pub fn fade_to(ctx: &egui::Context, id: &str) {
    let Some(index) = position(id) else {
        return;
    };
    let from = palette();
    CURRENT.store(index, Ordering::Relaxed);
    if let Ok(mut fading) = FADING.lock() {
        *fading = Some((from, ctx.input(|input| input.time)));
    }
    ctx.request_repaint();
}

/// Moves a fade forward. Call once per frame, before drawing.
pub fn animate(ctx: &egui::Context) {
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

/// Colours for classes, sessions and group members.
pub const PALETTE: [Color32; 6] = [
    rgb(0xD98BA0),
    rgb(0xE7B89A),
    rgb(0xB7C9A8),
    rgb(0xC7B3D6),
    rgb(0xA9C4D9),
    rgb(0xE3C78F),
];
/// The same palette as hex, for storing a class colour.
pub const PALETTE_HEX: [&str; 6] = [
    "#D98BA0", "#E7B89A", "#B7C9A8", "#C7B3D6", "#A9C4D9", "#E3C78F",
];

/// Nunito, a rounded variable face. SIL Open Font License 1.1: the licence
/// ships beside it as `assets/fonts/Nunito-OFL.txt`.
const NUNITO: &[u8] = include_bytes!("../../../assets/fonts/Nunito.ttf");

/// Draws the interface with Nunito instead of Inter, a step heavier at
/// every weight so text reads bold and soft. Its figures are tabular, so the
/// timer keeps its width as it counts.
pub fn rounded_fonts(fonts: &mut egui::FontDefinitions) {
    let weights = [600.0, 700.0, 800.0, 900.0];
    for (weight, wght) in fastframe_fonts::Weight::ALL.into_iter().zip(weights) {
        if !fonts.font_data.contains_key(weight.name()) {
            continue;
        }
        let mut face = egui::FontData::from_static(NUNITO);
        face.tweak.coords = egui::epaint::text::VariationCoords::new([(b"wght", wght)]);
        fonts
            .font_data
            .insert(weight.name().to_owned(), std::sync::Arc::new(face));
    }
}

pub const RADIUS: u8 = 16;
pub const RADIUS_SMALL: u8 = 10;

pub fn apply(ctx: &egui::Context) {
    set_visuals(ctx);
    ctx.all_styles_mut(|style| {
        style.spacing.item_spacing = egui::vec2(10.0, 8.0);
        style.spacing.button_padding = egui::vec2(14.0, 7.0);
        style.spacing.interact_size.y = 30.0;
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

    visuals.override_text_color = Some(palette.ink);
    visuals.window_fill = palette.surface;
    visuals.panel_fill = palette.background;
    visuals.extreme_bg_color = palette.field;
    visuals.faint_bg_color = palette.card;
    visuals.hyperlink_color = palette.accent;
    visuals.warn_fg_color = palette.warn;
    visuals.error_fg_color = palette.danger;
    visuals.selection.bg_fill = palette.accent_soft;
    visuals.selection.stroke = Stroke::new(1.0, palette.accent_deep);
    visuals.window_corner_radius = CornerRadius::same(RADIUS);
    visuals.menu_corner_radius = CornerRadius::same(RADIUS_SMALL);

    let widgets = &mut visuals.widgets;
    widgets.noninteractive.bg_fill = palette.card;
    widgets.noninteractive.weak_bg_fill = palette.card;
    widgets.noninteractive.bg_stroke = Stroke::new(1.0, palette.outline);
    widgets.noninteractive.fg_stroke = Stroke::new(1.0, palette.ink);
    widgets.noninteractive.corner_radius = radius;

    widgets.inactive.bg_fill = palette.accent_soft.gamma_multiply(0.55);
    widgets.inactive.weak_bg_fill = palette.accent_soft.gamma_multiply(0.55);
    widgets.inactive.bg_stroke = Stroke::new(1.0, palette.outline);
    widgets.inactive.fg_stroke = Stroke::new(1.0, palette.accent_deep);
    widgets.inactive.corner_radius = radius;

    widgets.hovered.bg_fill = palette.accent_soft;
    widgets.hovered.weak_bg_fill = palette.accent_soft;
    widgets.hovered.bg_stroke = Stroke::new(1.0, palette.accent);
    widgets.hovered.fg_stroke = Stroke::new(1.5, palette.accent_deep);
    widgets.hovered.corner_radius = radius;
    widgets.hovered.expansion = 1.0;

    widgets.active.bg_fill = palette.pressed;
    widgets.active.weak_bg_fill = palette.pressed;
    widgets.active.bg_stroke = Stroke::new(1.0, palette.accent);
    widgets.active.fg_stroke = Stroke::new(1.5, palette.accent_deep);
    widgets.active.corner_radius = radius;

    widgets.open = widgets.hovered;
    visuals
}

/// The sheet under the tabs. It is square on top so the selected tab can
/// join it, and rounded everywhere else.
pub fn sheet() -> Frame {
    let palette = palette();
    Frame::NONE
        .shadow(soft_shadow(14, 22))
        .fill(palette.surface)
        .stroke(Stroke::new(1.0, palette.outline))
        .corner_radius(CornerRadius {
            nw: 0,
            ne: RADIUS,
            sw: RADIUS,
            se: RADIUS,
        })
        .inner_margin(Margin::same(24))
}

/// A rounded group of related controls on the sheet.
pub fn card() -> Frame {
    let palette = palette();
    Frame::NONE
        .shadow(soft_shadow(6, 10))
        .fill(palette.card)
        .stroke(Stroke::new(1.0, palette.outline))
        .corner_radius(RADIUS)
        .inner_margin(Margin::same(16))
}

/// A diffuse shadow in the warm tone of the palette: the lift that makes
/// cards feel like they float above the sheet.
fn soft_shadow(blur: u8, alpha: u8) -> egui::epaint::Shadow {
    let base = palette().shadow;
    egui::epaint::Shadow {
        offset: [0, 4],
        blur,
        spread: 0,
        color: Color32::from_rgba_unmultiplied(base.r(), base.g(), base.b(), alpha),
    }
}

pub fn muted(text: impl Into<String>) -> egui::RichText {
    egui::RichText::new(text).color(palette().ink_soft)
}

/// A row of colour swatches to pick from. Returns true when one is chosen.
/// The chosen one springs up a little.
pub fn swatches(ui: &mut egui::Ui, chosen: &mut String) -> bool {
    let mut changed = false;
    let accent_deep = palette().accent_deep;
    ui.horizontal(|ui| {
        for (index, (colour, hex)) in PALETTE.iter().zip(PALETTE_HEX).enumerate() {
            let selected = chosen.eq_ignore_ascii_case(hex);
            let (rect, response) =
                ui.allocate_exact_size(egui::vec2(24.0, 24.0), egui::Sense::click());
            let grow = crate::motion::tween(
                ui,
                egui::Id::new(("studydesk.swatch", index)),
                f32::from(u8::from(selected)),
                0.4,
                crate::motion::ease_out_back,
            );
            let hover = crate::motion::tween(
                ui,
                response.id.with("hover"),
                f32::from(u8::from(response.hovered())),
                0.2,
                crate::motion::ease_in_out,
            );
            let radius = 10.0 + 1.5 * hover + 1.0 * grow.clamp(0.0, 1.2);
            ui.painter().circle_filled(rect.center(), radius, *colour);
            if grow > 0.01 {
                ui.painter().circle_stroke(
                    rect.center(),
                    radius + 3.0 * grow.clamp(0.0, 1.0),
                    Stroke::new(1.5, accent_deep.gamma_multiply(grow.clamp(0.0, 1.0))),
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
