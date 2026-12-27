use crate::kit::*;

const HERE: Level = Level::Atoms;

pub const ENTRIES: &[Entry] = &[
    Entry::new(HERE, "Checkbox", &["GCheckbox"], checkbox),
    Entry::new(HERE, "Check circle", &["GCheckCircle"], check_circle),
    Entry::new(HERE, "Color swatch", &["GColorSwatch"], color_swatch),
    Entry::new(HERE, "Day disc", &["GDayDisc"], day_disc),
    Entry::new(HERE, "Slider", &["GSlider"], slider),
    Entry::new(HERE, "Stepper", &["GStepper"], stepper),
    Entry::new(HERE, "Switch", &["GToggle", "GSwitch"], switch),
    Entry::new(
        HERE,
        "Text field",
        &["GTextField", "GFieldFrame", "GTextInput"],
        text_field,
    ),
    Entry::new(HERE, "Volume slider", &["GVolumeSlider"], volume),
];

fn checkbox(window: &mut Window, cx: &mut App) -> Variants {
    let checked = state("checkbox", true, window, cx);
    one(
        "Live",
        GCheckbox::new("live", "Remember me", *checked.read(cx)).on_change(set(&checked)),
    )
    .with(
        "States",
        row()
            .child(GCheckbox::new("off", "Off", false))
            .child(GCheckbox::new("on", "On", true))
            .child(GCheckbox::new("hover", "Hover", false).preview(Some(GPointer::Hover)))
            .child(GCheckbox::new("disabled", "Disabled", true).disabled(true)),
    )
}

fn check_circle(window: &mut Window, cx: &mut App) -> Variants {
    let done = state("check-circle", false, window, cx);
    let is_done = *done.read(cx);
    let tint = cx.theme().colors.success;
    one(
        "Live",
        GCheckCircle::new("live", "Done", is_done)
            .on_click(move |_, _, cx| put(&done, !is_done, cx)),
    )
    .with(
        "Tint and size",
        row()
            .child(GCheckCircle::new("todo", "To do", false).size(28.))
            .child(GCheckCircle::new("done", "Done", true).size(28.).tint(tint)),
    )
}

fn color_swatch(window: &mut Window, cx: &mut App) -> Variants {
    let chosen = state("swatch", 0usize, window, cx);
    let at = *chosen.read(cx);
    let colors = [
        GChartColor::Blue,
        GChartColor::Orange,
        GChartColor::Green,
        GChartColor::Violet,
    ];
    let swatches = colors.into_iter().enumerate().map(|(index, color)| {
        let chosen = chosen.clone();
        GColorSwatch::new(
            format!("swatch-{index}"),
            format!("Color {index}"),
            Some(color.on(cx)),
        )
        .selected(at == index)
        .on_click(move |_, _, cx| put(&chosen, index, cx))
    });
    one("Live", row().children(swatches)).with(
        "No color, checked",
        row().child(GColorSwatch::new("none", "None", None)).child(
            GColorSwatch::new("checked", "Checked", Some(cx.theme().colors.accent))
                .selected(true)
                .check(),
        ),
    )
}

fn day_disc(_: &mut Window, _: &mut App) -> Variants {
    one(
        "States",
        row()
            .child(GDayDisc::new("day", "3 May", 3))
            .child(GDayDisc::new("today", "4 May, today", 4).today(true))
            .child(GDayDisc::new("chosen", "5 May, chosen", 5).chosen(true))
            .child(GDayDisc::new("outside", "1 June", 1).outside(true)),
    )
}

fn slider(window: &mut Window, cx: &mut App) -> Variants {
    let value = state("slider", 0.6_f64, window, cx);
    one(
        "Live",
        column(360.).child(
            GSlider::new("live", *value.read(cx), 0., 1.)
                .label("Volume")
                .step(0.05)
                .format(|value| format!("{:.0}%", value * 100.))
                .on_change(set(&value)),
        ),
    )
    .with(
        "States",
        column(360.)
            .child(
                GSlider::new("hover", 0.3, 0., 1.)
                    .label("Hover")
                    .preview(Some(GPointer::Hover)),
            )
            .child(
                GSlider::new("disabled", 0.3, 0., 1.)
                    .label("Disabled")
                    .disabled(true),
            ),
    )
}

fn stepper(window: &mut Window, cx: &mut App) -> Variants {
    let value = state("stepper", 3_i64, window, cx);
    one(
        "Live",
        column(360.).child(
            GStepper::new("live", "Reminders", *value.read(cx), 0, 5).on_change(set(&value)),
        ),
    )
    .with(
        "At its end",
        column(360.).child(GStepper::new("end", "Reminders", 5, 0, 5)),
    )
}

fn switch(window: &mut Window, cx: &mut App) -> Variants {
    let on = state("switch", true, window, cx);
    one(
        "Live",
        column(360.).child(
            GToggle::new("live", "Notifications", *on.read(cx))
                .detail("Also when the window is closed.")
                .on_change(set(&on)),
        ),
    )
    .with(
        "States",
        column(360.)
            .child(GToggle::new("off", "Off", false))
            .child(GToggle::new("pressed", "Pressed", true).preview(Some(GPointer::Pressed)))
            .child(GToggle::new("disabled", "Disabled", true).disabled(true)),
    )
}

fn text_field(window: &mut Window, cx: &mut App) -> Variants {
    let name = field("name", window, cx, |input| input.placeholder("Your name"));
    let bio = field("bio", window, cx, |input| {
        input.multi_line(3, 6).with_text("Several lines, wrapped at the width of the field. It grows up to six lines, then scrolls.")
    });
    let arabic = field("arabic", window, cx, |input| {
        input.with_text("مرحبا بالعالم")
    });
    let emoji = field("emoji", window, cx, |input| {
        input.with_text("Family 👨‍👩‍👧‍👦, flag 🇫🇷, accent é")
    });
    let off = window.use_keyed_state("disabled", cx, |_, cx| {
        let mut input = GTextInput::new(cx).with_text("Read only");
        input.set_disabled(true, cx);
        input
    });
    let bare = field("bare", window, cx, |input| {
        input.placeholder("Without its frame")
    });
    one(
        "One line",
        column(360.).child(GTextField::new("Name", name)),
    )
    .with(
        "Several lines",
        column(360.).child(GTextField::new("About you", bio)),
    )
    .with(
        "Right to left",
        column(360.).child(GTextField::new("Arabic", arabic)),
    )
    .with("Emoji", column(360.).child(GTextField::new("Emoji", emoji)))
    .with("Disabled", column(360.).child(GTextField::new("Name", off)))
    .with("Bare", column(360.).child(GFieldFrame::new(bare).bare()))
}

fn volume(window: &mut Window, cx: &mut App) -> Variants {
    let level = state("volume", 0.7_f32, window, cx);
    let shown = *level.read(cx);
    one(
        "Live",
        on_stage().w(px(280.)).child(GVolumeSlider::new(
            "volume-live",
            "Volume",
            shown,
            move |value, cx| put(&level, value, cx),
        )),
    )
}
