use crate::kit::*;

const HERE: Level = Level::Organisms;

pub const ENTRIES: &[Entry] = &[
    Entry::new(
        HERE,
        "Chart",
        &["GChart", "GChartSeries", "GChartColor"],
        chart,
    ),
    Entry::new(HERE, "Gauge", &["GGauge", "GRings", "GFigure"], gauge),
    Entry::new(HERE, "Bars", &["GColumns", "GSegmentedBar"], bars),
    Entry::new(
        HERE,
        "Legend and usage",
        &["GLegendRow", "GUsageRow"],
        usage,
    ),
    Entry::new(HERE, "Metric tile", &["GMetricTile"], metric),
];

const POINTS: usize = 121;
const HOLE: std::ops::RangeInclusive<usize> = 70..=78;

fn wave(period: f32, height: f32) -> Vec<f32> {
    (0..POINTS)
        .map(|at| match at {
            at if HOLE.contains(&at) => f32::NAN,
            _ => ((at as f32 / (POINTS - 1) as f32 * period).sin() * 0.5 + 0.6) * height,
        })
        .collect()
}

fn load(id: &'static str) -> GChart {
    let xs = (0..POINTS)
        .map(|at| at as f32 / (POINTS - 1) as f32)
        .collect();
    let series = vec![
        GChartSeries::new("Apps", GChartColor::Blue, wave(21., 40.)),
        GChartSeries::new("System", GChartColor::Orange, wave(47., 12.)),
    ];
    GChart::new(id, "Load", xs, series, 100.)
}

fn chart(_: &mut Window, cx: &mut App) -> Variants {
    let card = |chart: GChart, cx: &App| {
        GCard::new(cx)
            .w(px(600.))
            .max_w_full()
            .p(px(16.))
            .child(chart)
    };
    let detailed = |chart: GChart| {
        chart
            .ticks(vec![
                (1., "100%".into()),
                (0.5, "50%".into()),
                (0., "0".into()),
            ])
            .times(vec!["5 min ago".into(), "now".into()])
            .readout(
                |x| format!("{:.0} s ago", (1. - x) * 300.),
                |value| format!("{value:.0}%"),
            )
    };
    one("Over each other", card(detailed(load("over")), cx))
        .with("Stacked", card(detailed(load("stacked")).stacked(), cx))
        .with("Bars", card(detailed(load("bars")).stacked().bars(), cx))
        .with("Mirrored", card(load("mirrored").mirrored(), cx))
        .with(
            "Read at a point",
            card(detailed(load("read")).preview(Some(0.4)), cx),
        )
        .with("Spark", column(200.).child(load("spark").spark(32.)))
}

fn gauge(_: &mut Window, _: &mut App) -> Variants {
    one(
        "Gauge",
        row()
            .child(GGauge::new("Used", 0.57, "57%", GChartColor::Magenta).size(96.))
            .child(
                GGauge::new("Memory", 0.7, "11 GB", GChartColor::Yellow)
                    .size(96.)
                    .parts(vec![(0.4, GChartColor::Yellow), (0.3, GChartColor::Violet)]),
            ),
    )
    .with(
        "Rings",
        GRings::new(
            "Today",
            vec![
                (0.8, GChartColor::Red),
                (0.55, GChartColor::Green),
                (0.3, GChartColor::Aqua),
            ],
        )
        .size(110.),
    )
    .with(
        "Figures",
        row()
            .child(GFigure::new("Steps", "8,240"))
            .child(GFigure::new("Rest", "7 h").color(GChartColor::Violet)),
    )
}

fn bars(_: &mut Window, _: &mut App) -> Variants {
    one(
        "Columns",
        column(320.).child(GColumns::new(
            "Cores",
            vec![0.6, 0.5, 0.3, 0.1, 0.8, 0.45],
            GChartColor::Blue,
        )),
    )
    .with(
        "Segmented",
        column(420.).child(GSegmentedBar::new(
            "Memory",
            vec![
                (0.4, GChartColor::Yellow),
                (0.2, GChartColor::Violet),
                (0.1, GChartColor::Aqua),
            ],
        )),
    )
}

fn usage(_: &mut Window, _: &mut App) -> Variants {
    one(
        "Legend",
        column(320.)
            .child(GLegendRow::new("Apps", "7.9 GB").color(GChartColor::Yellow))
            .child(
                GLegendRow::new("System", "3.1 GB")
                    .color(GChartColor::Violet)
                    .dense(),
            ),
    )
    .with(
        "Usage",
        column(320.)
            .child(
                GUsageRow::new(face("Browser", 18.), "Browser", "42%")
                    .share(0.8, GChartColor::Blue),
            )
            .child(
                GUsageRow::new(face("Music", 18.), "Music", "12%").share(0.25, GChartColor::Blue),
            ),
    )
}

fn metric(window: &mut Window, cx: &mut App) -> Variants {
    let chosen = state("metric", 0usize, window, cx);
    let at = *chosen.read(cx);
    let tiles = [
        ("cpu", "Processor", "38%", GChartColor::Blue),
        ("memory", "Memory", "11 GB", GChartColor::Yellow),
    ];
    one(
        "Live",
        row().children(tiles.into_iter().enumerate().map(
            |(index, (symbol, title, value, color))| {
                let chosen = chosen.clone();
                div().w(px(220.)).child(
                    GMetricTile::new(title, symbol, title, value, color)
                        .detail("Last five minutes")
                        .chart(load(symbol).spark(26.))
                        .selected(at == index)
                        .on_click(move |_, _, cx| put(&chosen, index, cx)),
                )
            },
        )),
    )
}
