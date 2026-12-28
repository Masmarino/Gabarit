use gpui::{App, Hsla};

use crate::theme::{ActiveTheme, alpha, hsla, mix};
use crate::tokens::{GGlassKind, glass};
use crate::tone::card_fill;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GGlassDensity {
    Thin,
    Regular,
    Thick,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GMaterial {
    Content {
        density: GGlassDensity,
        nested: bool,
    },
    Liquid {
        nested: bool,
    },
    LiquidThin,
    Selected,
    Tinted {
        tint: Hsla,
    },
    Hollow,
}

impl GMaterial {
    pub const fn content(density: GGlassDensity) -> Self {
        GMaterial::Content {
            density,
            nested: false,
        }
    }

    pub const fn liquid() -> Self {
        GMaterial::Liquid { nested: false }
    }

    pub const fn liquid_thin() -> Self {
        GMaterial::LiquidThin
    }

    pub const fn tinted(tint: Hsla) -> Self {
        GMaterial::Tinted { tint }
    }

    pub const fn hollow() -> Self {
        GMaterial::Hollow
    }

    /// The material as it lies on another glass.
    pub const fn nested(self) -> Self {
        match self {
            GMaterial::Content { density, .. } => GMaterial::Content {
                density,
                nested: true,
            },
            GMaterial::Liquid { .. } => GMaterial::Liquid { nested: true },
            other => other,
        }
    }

    pub fn tint(self, cx: &App) -> Hsla {
        let theme = cx.theme();
        let ink = theme.colors.ink;
        let toward_ink = |amount: f32| Hsla {
            a: 1.,
            ..mix(theme.glass_base(), ink, amount)
        };
        match self {
            GMaterial::Tinted { tint } => Hsla { a: 1., ..tint },
            GMaterial::Selected => ink_at(0.10, cx),
            GMaterial::Content {
                density: GGlassDensity::Regular,
                nested: false,
            } => hsla(card_fill(&theme.ground)),
            _ if theme.ground.kind == GGlassKind::Tinted => toward_ink(0.02),
            GMaterial::Content { density, nested } => match (density, nested) {
                (GGlassDensity::Thin, _) => ink_at(0.04, cx),
                (_, true) => ink_at(0.05, cx),
                (_, false) => toward_ink(0.07),
            },
            GMaterial::Liquid { nested: false } => toward_ink(0.07),
            GMaterial::Liquid { nested: true } => ink_at(0.08, cx),
            GMaterial::LiquidThin => ink_at(0.06, cx),
            GMaterial::Hollow => ink_at(0.05, cx),
        }
    }

    pub(super) fn line(self, cx: &App) -> Option<Hsla> {
        let theme = cx.theme();
        if theme.increase_contrast {
            return Some(theme.colors.border);
        }
        match self {
            GMaterial::Selected
            | GMaterial::Tinted { .. }
            | GMaterial::Content {
                density: GGlassDensity::Thin,
                ..
            } => None,
            _ => Some(ink_at(glass::FLAT_LINE, cx)),
        }
    }
}

fn ink_at(opacity: f32, cx: &App) -> Hsla {
    alpha(
        Hsla {
            a: 1.,
            ..cx.theme().colors.ink
        },
        opacity,
    )
}
