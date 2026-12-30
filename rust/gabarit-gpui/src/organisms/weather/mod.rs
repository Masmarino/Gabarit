mod days;
mod figures;
mod hours;
mod moment;
mod symbol;

pub use days::GForecastRow;
pub use figures::{GWeatherFigure, GWeatherFigures};
pub use hours::{GForecastHour, GForecastHours};
pub use moment::GMomentCard;
pub use symbol::GWeatherSymbol;

use gpui::{App, Hsla};

use crate::theme::{ActiveTheme, hsla};
use crate::tokens::GRgba;

/// What a symbol of the weather looks like from afar, by its name on Apple platforms (`cloud.rain.fill`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GWeatherTone {
    Sun,
    Cloud,
    Rain,
    Night,
}

impl GWeatherTone {
    pub fn of(symbol: &str) -> Self {
        let has = |part: &str| symbol.contains(part);
        if has("rain") || has("drizzle") || has("snow") || has("bolt") {
            GWeatherTone::Rain
        } else if has("moon") {
            GWeatherTone::Night
        } else if has("sun") {
            GWeatherTone::Sun
        } else {
            GWeatherTone::Cloud
        }
    }

    /// An opaque ground, light or dark, that ink stays readable on.
    pub fn ground(self, dark: bool) -> GRgba {
        GRgba::hex(match (self, dark) {
            (GWeatherTone::Sun, false) => 0xFFF1CC,
            (GWeatherTone::Cloud, false) => 0xE1E6EE,
            (GWeatherTone::Rain, false) => 0xD3E6FB,
            (GWeatherTone::Night, false) => 0xE1E0F8,
            (GWeatherTone::Sun, true) => 0x3A3120,
            (GWeatherTone::Cloud, true) => 0x2F343D,
            (GWeatherTone::Rain, true) => 0x1F3550,
            (GWeatherTone::Night, true) => 0x2B2A4A,
        })
    }
}

/// The colour of a chance of rain, written on a card.
pub(crate) fn rain_text(cx: &App) -> Hsla {
    hsla(GRgba::hex(if cx.theme().is_dark() {
        0x8CC4FF
    } else {
        0x14559A
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tone::{contrast, rgb};

    #[test]
    fn rain_shows_from_afar() {
        let tones = [
            "sun.max.fill",
            "cloud.sun.fill",
            "cloud.fill",
            "cloud.fog.fill",
            "cloud.moon.fill",
            "cloud.bolt.rain.fill",
            "cloud.snow.fill",
        ]
        .map(GWeatherTone::of);
        use GWeatherTone::*;
        assert_eq!(tones, [Sun, Sun, Cloud, Cloud, Night, Rain, Rain]);
    }

    #[test]
    fn ink_reads_on_every_ground() {
        for tone in [
            GWeatherTone::Sun,
            GWeatherTone::Cloud,
            GWeatherTone::Rain,
            GWeatherTone::Night,
        ] {
            assert!(contrast(rgb(GRgba::hex(0x15171C)), rgb(tone.ground(false))) >= 7.);
            assert!(contrast(rgb(GRgba::hex(0xF3F4F7)), rgb(tone.ground(true))) >= 7.);
        }
    }
}
