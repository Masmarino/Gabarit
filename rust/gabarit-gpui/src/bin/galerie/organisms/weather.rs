use gabarit_gpui::weather::temperature_color;

use crate::kit::*;

const HERE: Level = Level::Organisms;

pub const ENTRIES: &[Entry] = &[
    Entry::new(HERE, "Day curve", &["GDayCurve"], curves),
    Entry::new(HERE, "Week bars", &["GWeekBars", "GWeekDay"], week),
    Entry::new(HERE, "Figure row", &["GFigureRow"], figures),
];

fn day() -> Vec<f32> {
    (0..24)
        .map(|h| 7. - 4. * ((h as f32 - 3.) * std::f32::consts::PI / 12.).cos())
        .collect()
}

fn curves(_: &mut Window, cx: &mut App) -> Variants {
    let dark = cx.theme().is_dark();
    let curve = |id: &'static str| {
        GDayCurve::new(id, "Temperature", day(), (1., 13.), move |t| {
            temperature_color(t, dark)
        })
        .write(|t| format!("{t:.0}°"))
        .sun((500., "08:20"), (1040., "17:20"))
    };
    one("A day", div().w(px(560.)).child(curve("day")))
        .with(
            "Now, with rain",
            div().w(px(560.)).child(
                curve("now")
                    .now(700.)
                    .rain((0..24).map(|h| if h > 16 { 0.7 } else { 0. }).collect()),
            ),
        )
        .with(
            "Compared",
            div()
                .w(px(560.))
                .child(curve("compared").behind(day().into_iter().map(|t| t - 1.5).collect())),
        )
}

fn week(_: &mut Window, _: &mut App) -> Variants {
    let days = [
        ("Mon", 4., 11.),
        ("Tue", 7., 10.),
        ("Wed", 12., 21.),
        ("Thu", -3., 2.),
    ]
    .map(|(name, low, high)| GWeekDay::new(name, name, low, high));
    one(
        "One chosen",
        div()
            .w(px(320.))
            .child(GWeekBars::new("week", days.into(), 1, |_, _, _| {})),
    )
}

fn figures(_: &mut Window, _: &mut App) -> Variants {
    let row = |id: &'static str, chosen| {
        div().w(px(320.)).child(GFigureRow::new(
            id,
            "Wind",
            "14 km/h",
            "from the south",
            chosen,
            |_, _, _| {},
        ))
    };
    one("Plain", row("plain", false)).with("Chosen", row("chosen", true))
}
