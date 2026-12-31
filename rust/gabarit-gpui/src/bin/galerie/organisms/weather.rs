use crate::kit::*;

const HERE: Level = Level::Organisms;

pub const ENTRIES: &[Entry] = &[
    Entry::new(
        HERE,
        "Weather header",
        &["GWeatherHeader", "GSkyGround", "GSky"],
        header,
    ),
    Entry::new(
        HERE,
        "Day forecast",
        &["GDayForecast", "GDayMoment", "GForecastHour"],
        day,
    ),
    Entry::new(HERE, "Forecast row", &["GForecastRow", "GSkyRibbon"], days),
    Entry::new(
        HERE,
        "Figures",
        &["GWeatherFigures", "GWeatherFigure", "GWeatherGauge"],
        figures,
    ),
    Entry::new(HERE, "Weather symbol", &["GWeatherSymbol"], symbols),
];

fn header(_: &mut Window, _: &mut App) -> Variants {
    let page = |symbol: &'static str, lines: Vec<SharedString>| {
        div()
            .relative()
            .w(px(560.))
            .p(px(24.))
            .child(GSkyGround::new(symbol, 210.).radius(12.))
            .child(GWeatherHeader::new("11°", symbol, lines).labels(vec![
                ("thermometer".into(), "Feels like 9°".into()),
                ("wind".into(), "14 km/h".into()),
            ]))
    };
    one(
        "Overcast",
        page(
            "cloud.fill",
            vec!["Overcast.".into(), "Rain from 4 to 8.".into()],
        ),
    )
    .with("Sunny", page("sun.max.fill", vec!["Sunny.".into()]))
}

fn sky(symbols: &[&'static str]) -> Vec<SharedString> {
    symbols.iter().map(|symbol| (*symbol).into()).collect()
}

fn day(_: &mut Window, _: &mut App) -> Variants {
    let (cloud, rain, night) = ("cloud.fill", "cloud.rain.fill", "moon.stars.fill");
    let moments = vec![
        GDayMoment::new("Afternoon", "11°", cloud, sky(&[cloud, cloud, rain, rain])),
        GDayMoment::new("Evening", "9°", rain, sky(&[rain, rain, cloud, night])),
        GDayMoment::new("Tonight", "2°", night, sky(&[night, night, night])),
        GDayMoment::new(
            "Tomorrow",
            "4°",
            "sun.max.fill",
            sky(&["cloud.sun.fill", "sun.max.fill"]),
        ),
    ];
    let hours = vec![
        GForecastHour::new("Now", cloud, "11°").current(true),
        GForecastHour::new("3 pm", cloud, "11°").rain(0.3, "30 %"),
        GForecastHour::new("4 pm", rain, "10°").rain(0.95, "95 %"),
    ];
    one(
        "One chosen",
        div().w(px(640.)).child(
            GDayForecast::new("gallery-day", moments, 0, |_, _, _| {}).detail("Rain from 4", hours),
        ),
    )
}

fn days(_: &mut Window, _: &mut App) -> Variants {
    let row = |id: &'static str, symbol: &'static str, note: &'static str| {
        let night = "moon.stars.fill";
        GForecastRow::new(
            id,
            ("Friday", "1 Jan"),
            symbol,
            note,
            ("13°", "-7°"),
            |_, _, _| {},
        )
        .sky(sky(&[symbol, symbol, symbol, night]))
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
    let all = || {
        let daylight = GWeatherGauge::Daylight {
            rise: 0.36,
            set: 0.71,
            now: Some(0.58),
        };
        vec![
            GWeatherFigure::new("Wind", "14 km/h", "Gusts at 43").gauge(GWeatherGauge::Wind(45.)),
            GWeatherFigure::new("Sun", "08:44 – 17:02", "3 h left").gauge(daylight),
            GWeatherFigure::new("Humidity", "72 %", "Pleasant").gauge(GWeatherGauge::Water(0.72)),
            GWeatherFigure::new("UV", "1", "Low").gauge(GWeatherGauge::Harm(0.09)),
            GWeatherFigure::new("Visibility", "18 km", "Clear").gauge(GWeatherGauge::Level(0.9)),
        ]
    };
    one(
        "Two columns",
        div().w(px(360.)).child(GWeatherFigures::new(all(), 2)),
    )
    .with(
        "Three columns",
        div().w(px(560.)).child(GWeatherFigures::new(all(), 3)),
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
