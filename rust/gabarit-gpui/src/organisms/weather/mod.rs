mod curve;
mod figure;
mod week;

pub use curve::GDayCurve;
pub use figure::GFigureRow;
pub use week::{GWeekBars, GWeekDay};

use gpui::Hsla;

use crate::theme::hsla;
use crate::tokens::GRgba;

/// On a light ground, then on a dark one: the light ones are darker, to stand out from the page.
const TEMPERATURES: [(f32, u32, u32); 7] = [
    (-10., 0x7466E8, 0x9A8CFF),
    (0., 0x3F8FE8, 0x5AAEFF),
    (8., 0x22A7D6, 0x4CC9F0),
    (14., 0x2FAF6A, 0x5FD68B),
    (20., 0xE0A800, 0xF6D34A),
    (27., 0xF07F1A, 0xFF9F38),
    (35., 0xE5423A, 0xFF5A4F),
];

/// The colour of a temperature in degrees Celsius, always the same: a warm day looks warm next to any other.
pub fn temperature_color(celsius: f32, dark: bool) -> Hsla {
    let color = |at: usize| {
        let (_, light, on_dark) = TEMPERATURES[at];
        hsla(GRgba::hex(if dark { on_dark } else { light }))
    };
    let Some(above) = TEMPERATURES.iter().position(|(t, ..)| *t >= celsius) else {
        return color(TEMPERATURES.len() - 1);
    };
    if above == 0 {
        return color(0);
    }
    let (from, to) = (TEMPERATURES[above - 1].0, TEMPERATURES[above].0);
    let (cold, warm) = (color(above - 1).to_rgb(), color(above).to_rgb());
    let share = (celsius - from) / (to - from);
    let between = |a: f32, b: f32| a + (b - a) * share;
    gpui::Rgba {
        r: between(cold.r, warm.r),
        g: between(cold.g, warm.g),
        b: between(cold.b, warm.b),
        a: 1.,
    }
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_temperature_keeps_its_color() {
        let near = |a: Hsla, hex: u32| {
            let (a, b) = (a.to_rgb(), hsla(GRgba::hex(hex)).to_rgb());
            (a.r - b.r).abs() + (a.g - b.g).abs() + (a.b - b.b).abs() < 0.01
        };
        for (celsius, light, dark) in TEMPERATURES {
            assert!(near(temperature_color(celsius, false), light));
            assert!(near(temperature_color(celsius, true), dark));
        }
        assert!(near(temperature_color(-40., true), TEMPERATURES[0].2));
        assert!(near(temperature_color(48., false), TEMPERATURES[6].1));
    }
}
