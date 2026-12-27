mod color;
mod family;

pub use color::{alpha, black, hsla, legible_on, mix, white};
pub(crate) use family::families_replaced;
pub use family::{GTextExt, family, set_families, weight};

use std::borrow::Cow;

use gpui::{App, Global, Hsla, Window, WindowAppearance};

use crate::tokens::{
    self, GAccentTone, GColorRoles, GGlassKind, GGroundMode, GGroundSpec, GGroundToneValues, GRgba,
    grounds, tones,
};

pub type GColors = GColorRoles<Hsla>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum GAppearance {
    #[default]
    Light,
    Dark,
}

impl GAppearance {
    pub fn of(window: &Window) -> Self {
        match window.appearance() {
            WindowAppearance::Dark | WindowAppearance::VibrantDark => GAppearance::Dark,
            WindowAppearance::Light | WindowAppearance::VibrantLight => GAppearance::Light,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct GFrameColors {
    pub ground: Hsla,
    pub text: Hsla,
    pub text_secondary: Hsla,
    pub text_discret: Hsla,
    pub rim: Hsla,
    pub line: Hsla,
    pub hover: Hsla,
    pub selected: Hsla,
    pub close_hover: Hsla,
}

impl GFrameColors {
    pub fn on_ground(colors: &GColors) -> Self {
        GFrameColors {
            ground: alpha(colors.ink, 0.0),
            text: colors.ink,
            text_secondary: colors.ink_2,
            text_discret: colors.ink_3,
            rim: alpha(colors.ink, 0.14),
            line: alpha(colors.ink, 0.0),
            hover: alpha(colors.ink, 0.06),
            selected: alpha(colors.ink, 0.1),
            close_hover: alpha(colors.ink, 0.12),
        }
    }

    pub fn graphite() -> Self {
        use tokens::palette::*;
        GFrameColors {
            ground: hsla(GRAPHITE_950),
            text: hsla(GRAPHITE_100),
            text_secondary: hsla(GRAPHITE_300),
            text_discret: hsla(GRAPHITE_400),
            rim: hsla(GRAPHITE_700),
            line: hsla(GRAPHITE_700.opacity(0.7)),
            hover: hsla(GRAPHITE_100.opacity(0.05)),
            selected: hsla(GRAPHITE_100.opacity(0.09)),
            close_hover: hsla(GRAPHITE_100.opacity(0.12)),
        }
    }
}

#[derive(Clone, Debug)]
pub struct GTheme {
    pub appearance: GAppearance,
    pub colors: GColors,
    pub frame: GFrameColors,
    pub bars: GFrameColors,
    pub ground: GGroundSpec,
    pub tone: GGroundToneValues,
    pub own_ground: bool,
    pub accent: Option<GAccentTone>,
    pub reduce_motion: bool,
    pub increase_contrast: bool,
}

impl Global for GTheme {}

impl GTheme {
    pub fn new(appearance: GAppearance) -> Self {
        let (values, ground, tone) = match appearance {
            GAppearance::Light => (tokens::LIGHT, grounds::LIGHT, tones::LIGHT),
            GAppearance::Dark => (tokens::DARK, grounds::DARK, tones::DARK),
        };
        let colors = values.map(hsla);
        GTheme {
            appearance,
            colors,
            frame: GFrameColors::graphite(),
            bars: GFrameColors::on_ground(&colors),
            ground,
            tone,
            own_ground: false,
            accent: None,
            reduce_motion: false,
            increase_contrast: false,
        }
    }

    pub fn with_ground(spec: GGroundSpec) -> Self {
        let appearance = match spec.mode {
            GGroundMode::Light => GAppearance::Light,
            GGroundMode::Dark => GAppearance::Dark,
        };
        let base = GTheme::new(appearance);
        let tone = crate::tone::tone(&spec).unwrap_or(GGroundToneValues {
            veil: 1.0,
            ink: crate::tone::ink(&spec),
            ink2: tokens::glass::INK_SECONDARY_MAX,
            ink3: tokens::glass::INK_DISCRET_MAX,
            liquid: 0.0,
            shade: crate::tone::shade(&spec),
        });
        let mut colors = ground_colors(&spec, &tone, base.colors);
        colors.text_primary = colors.ink;
        colors.text_secondary = colors.ink_2;
        colors.text_discret = colors.ink_3;
        GTheme {
            colors,
            bars: GFrameColors::on_ground(&colors),
            ground: spec,
            tone,
            own_ground: true,
            ..base
        }
    }

    pub fn with_accent(mut self, accent: Option<GRgba>) -> Self {
        let values = match self.appearance {
            GAppearance::Light => tokens::LIGHT,
            GAppearance::Dark => tokens::DARK,
        };
        self.accent =
            accent.map(|accent| crate::tone::accent_tone(&self.ground, &self.tone, accent));
        let colors = &mut self.colors;
        match self.accent {
            Some(tone) => {
                colors.accent = hsla(tone.accent);
                colors.accent_text = hsla(tone.accent_text);
                colors.selected_fill = hsla(GRgba {
                    alpha: tone.selected,
                    ..tone.accent
                });
                colors.primary = hsla(tone.accent);
                colors.on_primary = hsla(tone.on_accent);
                colors.primary_hover = mix(colors.primary, colors.on_primary, 0.15);
            }
            None => {
                colors.accent = hsla(values.accent);
                colors.accent_text = hsla(values.accent_text);
                colors.selected_fill = hsla(values.selected_fill);
                colors.primary = hsla(values.primary);
                colors.on_primary = hsla(values.on_primary);
                colors.primary_hover = hsla(values.primary_hover);
            }
        }
        self
    }

    pub fn on_accent(&self) -> Option<Hsla> {
        self.accent.map(|tone| hsla(tone.on_accent))
    }

    pub fn on_error_fill(&self) -> Hsla {
        if self.accent.is_none() {
            return self.colors.on_primary;
        }
        hsla(match self.appearance {
            GAppearance::Light => tokens::LIGHT.on_primary,
            GAppearance::Dark => tokens::DARK.on_primary,
        })
    }

    pub fn glass_color(&self) -> Hsla {
        hsla(self.ground.glass)
    }

    pub(crate) fn glass_base(&self) -> Hsla {
        let g = &self.ground;
        if g.kind != GGlassKind::Tinted || g.stops.is_empty() {
            return self.glass_color();
        }
        let n = g.stops.len() as f32;
        let mean = |f: fn(&GRgba) -> f32| g.stops.iter().map(f).sum::<f32>() / n;
        let (v, k) = (self.tone.veil, g.glass);
        let seen = |avg: f32, glass: f32| avg * (1.0 - v) + glass * v;
        hsla(GRgba {
            red: seen(mean(|c| c.red), k.red),
            green: seen(mean(|c| c.green), k.green),
            blue: seen(mean(|c| c.blue), k.blue),
            alpha: 1.0,
        })
    }

    pub fn is_dark(&self) -> bool {
        self.appearance == GAppearance::Dark
    }
}

pub trait ActiveTheme {
    fn theme(&self) -> &GTheme;
}

impl ActiveTheme for App {
    fn theme(&self) -> &GTheme {
        self.global::<GTheme>()
    }
}

pub fn init(cx: &mut App) {
    let fonts = tokens::FONT_FILES
        .iter()
        .map(|(_, bytes)| Cow::Borrowed(*bytes))
        .collect();
    cx.text_system()
        .add_fonts(fonts)
        .expect("IBM Plex is embedded in the crate");
    cx.set_global(GTheme::new(GAppearance::Light));
}

pub fn ground_colors(spec: &GGroundSpec, tone: &GGroundToneValues, base: GColors) -> GColors {
    let kind = spec.kind.values();
    let at = |color: GRgba, opacity: f32| {
        hsla(GRgba {
            alpha: opacity,
            ..color
        })
    };
    let white = GRgba::hex(0xFFFFFF);
    GColors {
        ink: at(tone.ink, 1.0),
        ink_2: at(tone.ink, tone.ink2),
        ink_3: at(tone.ink, tone.ink3),
        ground_veil: at(spec.glass, tone.veil),
        glass_thin: at(spec.glass, kind.thin),
        glass_regular: at(spec.glass, kind.regular),
        glass_thick: at(spec.glass, kind.thick),
        glass_liquid: at(white, tone.liquid),
        glass_rim: at(white, kind.rim),
        glass_rim_edge: at(white, kind.rim_edge),
        liquid_rim: at(white, kind.liquid_rim),
        liquid_rim_soft: at(white, kind.liquid_rim_soft),
        glass_rim_top: at(white, kind.rim_top),
        glass_rim_bottom: at(white, kind.rim_bottom),
        glass_sheen: at(white, kind.sheen),
        liquid_rim_top: at(white, kind.liquid_rim_top),
        liquid_rim_bottom: at(white, kind.liquid_rim_bottom),
        liquid_sheen: at(white, kind.liquid_sheen),
        glass_shadow: at(tone.shade, kind.shadow),
        glass_shadow_near: at(tone.shade, kind.shadow_near),
        liquid_shadow: at(tone.shade, kind.liquid_shadow),
        glass_hollow: at(tone.shade, kind.hollow),
        ..base
    }
}

fn replace(mut theme: GTheme, cx: &mut App) {
    if let Some(current) = cx.try_global::<GTheme>() {
        theme.reduce_motion = current.reduce_motion;
        theme.increase_contrast = current.increase_contrast;
    }
    cx.set_global(theme);
    cx.refresh_windows();
}

pub fn set_appearance(appearance: GAppearance, cx: &mut App) {
    let current = cx.try_global::<GTheme>();
    let own = current
        .filter(|theme| theme.own_ground)
        .map(|theme| theme.ground);
    let accent = current
        .and_then(|theme| theme.accent)
        .map(|tone| tone.accent);
    let theme = match own {
        Some(spec) => GTheme::with_ground(spec),
        None => GTheme::new(appearance),
    };
    replace(theme.with_accent(accent), cx);
}

pub fn set_accent(accent: Option<GRgba>, cx: &mut App) {
    let theme = cx.theme().clone().with_accent(accent);
    replace(theme, cx);
}

pub fn set_ground(ground: Option<GGroundSpec>, appearance: GAppearance, cx: &mut App) {
    match ground {
        Some(spec) => replace(GTheme::with_ground(spec), cx),
        None => replace(GTheme::new(appearance), cx),
    }
}

// The app reads the system's setting; GPUI does not.
pub fn set_increase_contrast(increase: bool, cx: &mut App) {
    if cx.theme().increase_contrast != increase {
        cx.global_mut::<GTheme>().increase_contrast = increase;
        cx.refresh_windows();
    }
}

pub fn follow_system_appearance(window: &mut Window, cx: &mut App) {
    set_appearance(GAppearance::of(window), cx);
    window
        .observe_window_appearance(|window, cx| set_appearance(GAppearance::of(window), cx))
        .detach();
}
