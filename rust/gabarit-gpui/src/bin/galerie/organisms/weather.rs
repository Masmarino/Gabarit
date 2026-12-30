use crate::kit::*;

const HERE: Level = Level::Organisms;

pub const ENTRIES: &[Entry] = &[
    Entry::new(HERE, "Moment card", &["GMomentCard"], moments),
    Entry::new(
        HERE,
        "Forecast hours",
        &["GForecastHours", "GForecastHour"],
        hours,
    ),
    Entry::new(HERE, "Forecast row", &["GForecastRow"], days),
    Entry::new(
        HERE,
        "Figures",
        &["GWeatherFigures", "GWeatherFigure"],
        figures,
    ),
    Entry::new(
        HERE,
        "Weather symbol",
        &["GWeatherSymbol", "GWeatherTone"],
        symbols,
    ),
];

fn moments(_: &mut Window, _: &mut App) -> Variants {
    let card = |id: &'static str, value: &'static str, symbol: &'static str, note: &'static str| {
        GMomentCard::new(id, "This evening", value, symbol, note, |_, _, _| {})
    };
    one(
        "One chosen",
        div()
            .w(px(720.))
            .flex()
            .gap(px(10.))
            .child(card("sun", "21°", "sun.max.fill", "Sunny").chosen(true))
            .child(card("cloud", "11°", "cloud.fill", "Overcast"))
            .child(card("rain", "9°", "cloud.rain.fill", "Rain until 8"))
            .child(card("night", "2°", "moon.stars.fill", "Clear")),
    )
}

fn hours(_: &mut Window, _: &mut App) -> Variants {
    let hour = GForecastHour::new;
    one(
        "Now, then rain",
        div().w(px(420.)).child(GForecastHours::new(vec![
            hour("Now", "cloud.fill", "11°", "").current(true),
            hour("15 h", "cloud.fill", "11°", "30 %"),
            hour("16 h", "cloud.rain.fill", "10°", "75 %"),
        ])),
    )
}

fn days(_: &mut Window, _: &mut App) -> Variants {
    let row = |id: &'static str, symbol: &'static str, note: &'static str| {
        GForecastRow::new(
            id,
            ("Friday", "1 Jan"),
            symbol,
            note,
            ("13°", "-7°"),
            |_, _, _| {},
        )
    };
    one(
        "Dry",
        div().w(px(360.)).child(row("dry", "sun.max.fill", "Sunny")),
    )
    .with(
        "Wet",
        div()
            .w(px(360.))
            .child(row("wet", "cloud.rain.fill", "Rain, 8 mm").rain("90 %")),
    )
}

fn figures(_: &mut Window, _: &mut App) -> Variants {
    let four = || {
        vec![
            GWeatherFigure::new("wind", "Wind", "14 km/h", "Gusts at 43"),
            GWeatherFigure::new("drop", "Humidity", "72 %", "Pleasant"),
            GWeatherFigure::new("sun", "UV", "1", "Low"),
            GWeatherFigure::new("eye", "Visibility", "18 km", "Clear"),
        ]
    };
    one(
        "Two columns",
        div().w(px(360.)).child(GWeatherFigures::new(four(), 2)),
    )
    .with(
        "Three columns",
        div().w(px(560.)).child(GWeatherFigures::new(four(), 3)),
    )
}

fn symbols(_: &mut Window, _: &mut App) -> Variants {
    let names = [
        "sun.max.fill",
        "cloud.sun.fill",
        "cloud.fill",
        "cloud.fog.fill",
        "cloud.rain.fill",
        "cloud.snow.fill",
        "cloud.bolt.rain.fill",
        "cloud.moon.fill",
        "moon.stars.fill",
        "sunset.fill",
    ];
    one(
        "All",
        div()
            .flex()
            .gap(px(16.))
            .children(names.map(|name| GWeatherSymbol::new(name, 48.))),
    )
}
