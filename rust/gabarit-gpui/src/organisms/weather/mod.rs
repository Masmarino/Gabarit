mod day;
mod days;
mod figures;
mod header;
mod sky;
mod symbol;

pub use day::{GDayForecast, GDayMoment, GForecastHour};
pub use days::GForecastRow;
pub use figures::{GWeatherFigure, GWeatherFigures, GWeatherGauge};
pub use header::GWeatherHeader;
pub use sky::{GSky, GSkyGround, GSkyRibbon};
pub use symbol::GWeatherSymbol;

use gpui::{App, Hsla};

use crate::theme::{ActiveTheme, hsla};
use crate::tokens::GRgba;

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
    fn a_symbol_names_its_sky() {
        let skies = [
            "sun.max.fill",
            "cloud.sun.fill",
            "cloud.fill",
            "cloud.fog.fill",
            "cloud.rain.fill",
            "cloud.snow.fill",
            "cloud.bolt.rain.fill",
            "cloud.moon.fill",
        ]
        .map(GSky::of);
        assert_eq!(skies, GSky::ALL);
        assert_eq!(GSky::of("moon.stars.fill"), GSky::Night);
    }

    #[test]
    fn ink_reads_on_every_sky() {
        for sky in GSky::ALL {
            assert!(
                contrast(rgb(GRgba::hex(0x15171C)), rgb(sky.wash(false))) >= 7.,
                "{sky:?}, light"
            );
            assert!(
                contrast(rgb(GRgba::hex(0xF3F4F7)), rgb(sky.wash(true))) >= 7.,
                "{sky:?}, dark"
            );
        }
    }
}
