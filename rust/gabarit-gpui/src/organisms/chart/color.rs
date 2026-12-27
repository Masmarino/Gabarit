use crate::theme::{ActiveTheme, alpha, hsla};
use crate::tokens::GRgba;
use gpui::{App, Hsla};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GChartColor {
    Blue,
    Orange,
    Aqua,
    Yellow,
    Magenta,
    Green,
    Violet,
    Red,
}

impl GChartColor {
    pub const ALL: [GChartColor; 8] = [
        GChartColor::Blue,
        GChartColor::Orange,
        GChartColor::Aqua,
        GChartColor::Yellow,
        GChartColor::Magenta,
        GChartColor::Green,
        GChartColor::Violet,
        GChartColor::Red,
    ];

    const fn values(self) -> (u32, u32) {
        match self {
            GChartColor::Blue => (0x257DE0, 0x338CED),
            GChartColor::Orange => (0xF47230, 0xE76624),
            GChartColor::Aqua => (0x00B894, 0x00A888),
            GChartColor::Yellow => (0xF2A600, 0xD28E05),
            GChartColor::Magenta => (0xEE7FAC, 0xE24D8B),
            GChartColor::Green => (0x008A17, 0x0AAC23),
            GChartColor::Violet => (0x6A4CE2, 0x9887EF),
            GChartColor::Red => (0xEC4647, 0xEB6263),
        }
    }

    pub fn on(self, cx: &App) -> Hsla {
        self.on_ground(cx.theme().is_dark())
    }

    pub fn on_ground(self, dark: bool) -> Hsla {
        let (light, on_dark) = self.values();
        hsla(GRgba::hex(if dark { on_dark } else { light }))
    }
}

#[derive(Clone, Copy)]
pub(super) struct Inks {
    pub(super) text: Hsla,
    pub(super) quiet: Hsla,
    pub(super) line: Hsla,
    pub(super) track: Hsla,
}

impl Inks {
    pub(super) fn of(dark: bool, cx: &App) -> Self {
        if dark {
            use crate::theme::white;
            return Inks {
                text: white(0.92),
                quiet: white(0.6),
                line: white(0.1),
                track: white(0.14),
            };
        }
        let colors = &cx.theme().colors;
        Inks {
            text: colors.text_primary,
            quiet: colors.text_secondary,
            line: alpha(colors.text_primary, 0.1),
            track: alpha(colors.text_primary, 0.12),
        }
    }
}
