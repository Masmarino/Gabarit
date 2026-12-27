use crate::kit::*;
use gabarit_gpui::tokens::radius;

const HERE: Level = Level::Atoms;

pub const ENTRIES: &[Entry] = &[
    Entry::new(HERE, "Blank", &["GBlank"], blank_page),
    Entry::new(HERE, "Color bar", &["GColorBar"], color_bar_page),
    Entry::new(HERE, "Disc", &["GDisc"], disc_page),
    Entry::new(HERE, "Divider", &["GDivider"], divider_page),
    Entry::new(HERE, "Drop line", &["GDropLine"], drop_line_page),
    Entry::new(HERE, "Panel", &["GPanel"], panel_page),
    Entry::new(HERE, "Ring", &["GRing"], ring_page),
    Entry::new(HERE, "Tip", &["GTip", "GSide"], tip_page),
];

fn blank_page(_: &mut Window, _: &mut App) -> Variants {
    one(
        "In place of a missing picture",
        div()
            .w(px(200.))
            .h(px(100.))
            .child(GBlank::new(radius::ROW).size_full()),
    )
}

fn color_bar_page(_: &mut Window, cx: &mut App) -> Variants {
    let accent = cx.theme().colors.accent;
    one(
        "Standing",
        div().w(px(28.)).child(GColorBar::standing(accent, 36.)),
    )
    .with(
        "On the edge of a box",
        frame(220., 64., cx).child(GColorBar::new(accent).edge(12.)),
    )
}

fn disc_page(_: &mut Window, cx: &mut App) -> Variants {
    let colors = cx.theme().colors;
    one(
        "Color, gradient, icon",
        row()
            .child(GDisc::new(48.).color(colors.accent))
            .child(GDisc::new(48.).gradient(135., colors.accent, colors.success))
            .child(
                GDisc::new(48.)
                    .color(colors.track)
                    .icon("bell", 22., colors.text_primary),
            )
            .child(GDisc::new(48.).color(colors.surface).rim(colors.border)),
    )
}

fn divider_page(_: &mut Window, _: &mut App) -> Variants {
    one("Horizontal", column(320.).child(GDivider::horizontal()))
        .with(
            "With a label",
            column(320.).child(GDivider::horizontal().label("Today")),
        )
        .with("Vertical", row().child(GDivider::vertical(32.)))
}

fn drop_line_page(_: &mut Window, cx: &mut App) -> Variants {
    let place = |line: GDropLine, cx: &App| {
        div()
            .relative()
            .w(px(220.))
            .p(px(12.))
            .child(words("A row being passed over", cx))
            .child(line)
    };
    one("Above", place(GDropLine::above(), cx)).with("Below", place(GDropLine::below(), cx))
}

fn panel_page(_: &mut Window, cx: &mut App) -> Variants {
    let colors = cx.theme().colors;
    let sized = |panel: GPanel| panel.w(px(180.)).h(px(90.));
    one(
        "Plain, edged, gradient",
        row()
            .child(sized(GPanel::new(radius::GLASS, colors.track)))
            .child(sized(
                GPanel::new(radius::GLASS, colors.surface).rim(colors.border),
            ))
            .child(sized(
                GPanel::gradient(radius::GLASS, colors.accent, colors.success).angle(135.),
            )),
    )
}

fn ring_page(_: &mut Window, cx: &mut App) -> Variants {
    one(
        "Around a picture",
        row()
            .child(GRing::new(Some(cx.theme().colors.accent)).child(face("Marie Curie", 48.)))
            .child(GRing::new(None).child(face("Paul Langevin", 48.))),
    )
}

fn tip_page(_: &mut Window, cx: &mut App) -> Variants {
    let sides = [GSide::Top, GSide::Bottom, GSide::Left, GSide::Right];
    one(
        "On each side",
        row().children(sides.map(|side| {
            frame(90., 70., cx)
                .child(GTip::new(side, px(45.), px(35.)).color(cx.theme().colors.accent))
        })),
    )
}
