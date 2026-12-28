use crate::kit::*;
use gabarit_gpui::player::transport;

const HERE: Level = Level::Organisms;

pub const ENTRIES: &[Entry] = &[
    Entry::new(HERE, "Image cropper", &["GImageCropper"], cropper),
    Entry::new(
        HERE,
        "Media shelf",
        &["GMediaShelf", "GMediaCard", "GMediaHeader"],
        shelf,
    ),
    Entry::new(HERE, "Mini player", &["GMiniPlayer", "transport"], mini),
    Entry::new(
        HERE,
        "Now playing",
        &["GNowPlaying", "GPlayingTitle"],
        now_playing,
    ),
    Entry::new(
        HERE,
        "Photo stack",
        &["GPhotoStack", "GPhotoStackLabels"],
        stack,
    ),
    Entry::new(
        HERE,
        "Player controls",
        &["GScrubber", "GPlayerToggle", "GPlayerNote"],
        controls,
    ),
];

const PICTURE: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="400" height="300"><defs><linearGradient id="g" x2="1" y2="1"><stop stop-color="#4f8cff"/><stop offset="1" stop-color="#b06bff"/></linearGradient></defs><rect width="400" height="300" fill="url(#g)"/><circle cx="200" cy="150" r="70" fill="#fff" fill-opacity=".6"/></svg>"##;

fn cropper(window: &mut Window, cx: &mut App) -> Variants {
    let image = window.use_keyed_state("picture", cx, |_, _| {
        std::sync::Arc::new(gpui::Image::from_bytes(
            gpui::ImageFormat::Svg,
            PICTURE.as_bytes().to_vec(),
        ))
    });
    let image = image.read(cx).clone();
    let place = state("crop", (0.5_f32, 0.5_f32, 1.0_f32), window, cx);
    let (x, y, zoom) = *place.read(cx);
    let (width, height) = (320. * zoom, 240. * zoom);
    let shown = Bounds::new(
        point(240. * x - width / 2., 240. * y - height / 2.),
        size(width, height),
    );
    let moved = place.clone();
    one(
        "Drag to move, scroll to enlarge",
        GImageCropper::new("cropper", image, 240., shown)
            .on_move(move |dx, dy, _, cx| {
                put(
                    &moved,
                    (x + dx as f32 / 240., y + dy as f32 / 240., zoom),
                    cx,
                );
            })
            .on_zoom(move |factor, _, cx| {
                put(&place, (x, y, (zoom * factor as f32).clamp(1., 4.)), cx);
            }),
    )
}

fn stack(window: &mut Window, cx: &mut App) -> Variants {
    let index = state("stack", 0_usize, window, cx);
    let shown = *index.read(cx);
    let accent = cx.theme().colors.accent;
    let pile = |id: &'static str| {
        let index = index.clone();
        let labels = GPhotoStackLabels {
            open: "Open".into(),
            previous: "Previous".into(),
            next: "Next".into(),
        };
        GPhotoStack::new(id, shown, 220., 220., labels)
            .pictures((0..5).map(|rank| {
                let shade = accent.alpha(0.3 + 0.15 * rank as f32);
                GMediaTile::photo(220., 220.).shades(shade, accent)
            }))
            .on_turn(move |to, _, cx| put(&index, to, cx))
    };
    one(
        "Received, sent",
        row()
            .child(pile("received"))
            .child(pile("sent").mirrored(true)),
    )
}

fn shelf(_: &mut Window, cx: &mut App) -> Variants {
    let cards = (0..6).map(|index| {
        GMediaCard::new(
            format!("album-{index}"),
            140.,
            format!("Album {}", index + 1),
            "Piano",
            artwork(140.),
        )
    });
    one(
        "Shelf",
        div()
            .w_full()
            .child(GMediaShelf::new("shelf", 0.).children(cards)),
    )
    .with(
        "Header",
        column(560.).child(
            GMediaHeader::new("Album", "Preludes", artwork(140.))
                .subtitle("12 tracks")
                .glow(Some(cx.theme().colors.accent))
                .action(GButton::new("listen", "Listen").icon("play-fill").primary()),
        ),
    )
}

fn mini(_: &mut Window, cx: &mut App) -> Variants {
    let ink = cx.theme().colors.text_primary;
    one(
        "At the foot of a window",
        column(360.).child(
            GMiniPlayer::new("mini", "Prelude in C", "Piano", artwork(40.))
                .control(transport("mini-play", "pause-fill", "Pause", 16., 32., ink))
                .control(transport(
                    "mini-next",
                    "skip-forward-fill",
                    "Next",
                    16.,
                    32.,
                    ink,
                )),
        ),
    )
}

fn now_playing(_: &mut Window, cx: &mut App) -> Variants {
    let tint = GChartColor::Violet.on(cx);
    one(
        "Sheet",
        frame(380., 420., cx).child(
            GNowPlaying::new("now-playing", tint)
                .body(GPlayingTitle::new("Prelude in C", "Piano", artwork(200.)))
                .foot(words("What comes below", cx).p(px(16.)))
                .on_close(|_, _, _| {}),
        ),
    )
    .with(
        "Compact title",
        on_stage().w(px(400.)).child(
            GPlayingTitle::new("Prelude in C", "Piano", artwork(48.)).compact(
                "title",
                "Show the cover",
                |_, _, _| {},
            ),
        ),
    )
}

fn controls(window: &mut Window, cx: &mut App) -> Variants {
    let share = state("scrubber", 0.3_f32, window, cx);
    let shown = *share.read(cx);
    let on = state("player-toggle", true, window, cx);
    let lit = *on.read(cx);
    let seconds = |share: f32| {
        let seconds = (share * 180.) as u32;
        format!("{}:{:02}", seconds / 60, seconds % 60)
    };
    one(
        "Scrubber, live",
        on_stage().w(px(400.)).child(GScrubber::new(
            "scrubber",
            shown,
            seconds(shown),
            format!("-{}", seconds(1. - shown)),
            move |to, _, cx| put(&share, to, cx),
        )),
    )
    .with(
        "Toggles",
        on_stage()
            .flex()
            .gap(px(12.))
            .child(
                GPlayerToggle::new("shuffle", "shuffle", "Shuffle", lit)
                    .on_click(move |_, _, cx| put(&on, !lit, cx)),
            )
            .child(
                GPlayerToggle::new("words", "quotes", "Words", false)
                    .opens(true, None::<SharedString>),
            ),
    )
    .with(
        "Notes",
        GPlayerNote::new("Lossless").lit("waveform", cx.theme().colors.accent),
    )
}
