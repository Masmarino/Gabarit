use crate::kit::*;
use gabarit_gpui::call_stage::{call_control, overlay_control, screen_control};
use gabarit_gpui::call_window::call_window;

const HERE: Level = Level::Organisms;

pub const ENTRIES: &[Entry] = &[
    Entry::new(
        HERE,
        "Call bar",
        &["GCallBar", "GCallStatus", "GCallControl", "call_control"],
        bar,
    ),
    Entry::new(HERE, "Call lobby", &["GCallLobby"], lobby),
    Entry::new(
        HERE,
        "Call window",
        &["call_window", "GCallPictures", "GDeviceList"],
        call_window_page,
    ),
    Entry::new(HERE, "Participant tile", &["GParticipantTile"], participant),
    Entry::new(HERE, "Screen share", &["GOwnShare", "GSharePanel"], share),
    Entry::new(
        HERE,
        "Zoom controls",
        &["GZoomControls", "GZoomWords"],
        zoom,
    ),
];

fn bar(_: &mut Window, _: &mut App) -> Variants {
    one(
        "Controls",
        on_stage().child(
            GCallBar::new(tokens::radius::GLASS)
                .child(call_control(
                    "microphone",
                    "microphone",
                    "Mute",
                    GCallControl::On,
                ))
                .child(call_control(
                    "camera",
                    "video-camera-slash",
                    "Camera",
                    GCallControl::Off,
                ))
                .child(call_control(
                    "leave",
                    "phone-disconnect",
                    "Leave",
                    GCallControl::Leave,
                )),
        ),
    )
    .with(
        "Status",
        column(360.)
            .child(GCallStatus::new("phone", "In a call", true).trailing("12:04"))
            .child(GCallStatus::new("phone", "Calling", false)),
    )
    .with(
        "Over a video",
        on_stage()
            .flex()
            .gap(px(12.))
            .child(overlay_control("overlay", "arrows-out", "Full screen"))
            .child(screen_control(
                "screen",
                "monitor-arrow-up",
                "Share a screen",
            )),
    )
}

fn lobby(_: &mut Window, _: &mut App) -> Variants {
    one(
        "Nobody yet",
        on_stage().w(px(420.)).child(
            GCallLobby::new("microphone", "Laboratory", "Nobody is here")
                .action(GStageButton::new("join", "phone", "Join").tone(GStageTone::Go)),
        ),
    )
    .with(
        "Two people",
        on_stage().w(px(420.)).child(
            GCallLobby::new("microphone", "Laboratory", "Nobody is here")
                .people(
                    Some("Marie and Paul"),
                    vec![
                        face("Marie Curie", 40.).into_any_element(),
                        face("Paul Langevin", 40.).into_any_element(),
                    ],
                )
                .note("lock", "Encrypted from end to end")
                .action(GStageButton::new("join-two", "phone", "Join").tone(GStageTone::Go)),
        ),
    )
}

fn call_window_page(_: &mut Window, cx: &mut App) -> Variants {
    one(
        "Window",
        frame(420., 220., cx)
            .child(call_window("call-window", cx).child(div().p(px(20.)).child("Marie Curie"))),
    )
    .with(
        "Pictures",
        frame(420., 220., cx).child(GCallPictures::new()),
    )
    .with(
        "Devices",
        column(280.).child(
            GDeviceList::new()
                .kind("Microphone")
                .device("built-in", "Built-in microphone", |_, _, _| {})
                .device("headset", "Headset", |_, _, _| {})
                .kind("Camera")
                .device("front", "Front camera", |_, _, _| {}),
        ),
    )
}

fn participant(_: &mut Window, cx: &mut App) -> Variants {
    let red = cx.theme().colors.error;
    one(
        "States",
        on_stage()
            .w(px(720.))
            .flex()
            .gap(px(12.))
            .child(
                GParticipantTile::new("speaking", "Marie Curie", 240.)
                    .avatar(face("Marie Curie", 72.))
                    .speaking(true),
            )
            .child(
                GParticipantTile::new("muted", "Paul Langevin", 240.)
                    .avatar(face("Paul Langevin", 72.))
                    .state(true, "microphone-slash", red),
            )
            .child(
                div().w(px(140.)).flex_none().child(
                    GParticipantTile::new("compact", "Irène Joliot", 140.)
                        .compact(true)
                        .avatar(face("Irène Joliot", 40.)),
                ),
            ),
    )
}

fn share(_: &mut Window, cx: &mut App) -> Variants {
    one(
        "What you share",
        on_stage().w(px(420.)).child(
            GOwnShare::new(
                "You are sharing your screen",
                "Everyone in the call sees it",
            )
            .action(GStageButton::new("stop", "x", "Stop").tone(GStageTone::Stop)),
        ),
    )
    .with(
        "Panel",
        frame(460., 260., cx).child(
            GSharePanel::new(420., "Share your screen", "Choose what the others see").child(
                row()
                    .child(GSourceTile::new("one", "monitor", "Screen 1"))
                    .child(GSourceTile::new("two", "app-window", "Notes")),
            ),
        ),
    )
}

fn zoom(window: &mut Window, cx: &mut App) -> Variants {
    let level = state("share-zoom", 100_i32, window, cx);
    let shown = *level.read(cx);
    let change = |to: i32| {
        let level = level.clone();
        move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| put(&level, to.clamp(50, 200), cx)
    };
    let labels = GZoomWords {
        out: "Zoom out".into(),
        out_hint: "Zoom out".into(),
        fit: "Fit".into(),
        fit_hint: "Fit to the window".into(),
        into: "Zoom in".into(),
        into_hint: "Zoom in".into(),
    };
    one(
        "Live",
        on_stage().child(
            GZoomControls::new(labels, change(shown - 25), change(100), change(shown + 25))
                .level(Some(format!("{shown}%")))
                .ends(shown == 50, shown == 200),
        ),
    )
}
