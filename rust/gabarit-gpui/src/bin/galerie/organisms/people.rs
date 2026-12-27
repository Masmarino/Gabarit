use crate::kit::*;
use gabarit_gpui::story_viewer::{story_button, story_head, story_note};

const HERE: Level = Level::Organisms;

pub const ENTRIES: &[Entry] = &[
    Entry::new(
        HERE,
        "Plan",
        &["GPlanCard", "GLitCard", "GPathStep", "GPathState"],
        plan_page,
    ),
    Entry::new(
        HERE,
        "Profile card",
        &[
            "GProfileCard",
            "GProfileGround",
            "GProfileMark",
            "GProfileInk",
            "GProfileReply",
        ],
        profile,
    ),
    Entry::new(
        HERE,
        "Story",
        &["GStoryCard", "GStoryViews", "GStoryReply", "GStoryPerson"],
        story,
    ),
];

fn plan_page(window: &mut Window, cx: &mut App) -> Variants {
    let chosen = state("plan", 1usize, window, cx);
    let at = *chosen.read(cx);
    let colors = cx.theme().colors;
    let plans = [("Monthly", "4 €", "a month"), ("For life", "99 €", "once")];
    let step = |title: &'static str, detail: &'static str, state: GPathState| {
        GPathStep::new(
            title,
            detail,
            state,
            (colors.accent, colors.accent, colors.surface),
            icon("star", px(18.), colors.text_primary),
        )
    };
    one(
        "Plans, live",
        row().children(
            plans
                .into_iter()
                .enumerate()
                .map(|(index, (name, price, period))| {
                    let chosen = chosen.clone();
                    div().w(px(200.)).child(
                        GPlanCard::new(name, name, price, period, at == index)
                            .on_click(move |_, _, cx| put(&chosen, index, cx)),
                    )
                }),
        ),
    )
    .with(
        "Lit card",
        GLitCard::new(tokens::radius::GLASS, colors.accent)
            .w(px(320.))
            .p(px(20.))
            .child(
                div()
                    .text_color(colors.text_primary)
                    .child("Thank you for your support"),
            ),
    )
    .with(
        "Path",
        column(420.)
            .child(step("One month", "A badge", GPathState::Reached).rail(None, Some(true)))
            .child(
                step("Six months", "A golden touch", GPathState::Here)
                    .rail(Some(true), Some(false)),
            )
            .child(step("One year", "A decoration", GPathState::Ahead).rail(Some(false), None)),
    )
}

fn profile(window: &mut Window, cx: &mut App) -> Variants {
    let reply = field("profile-reply", window, cx, |input| {
        input.placeholder("Write to Marie")
    });
    let colors = cx.theme().colors;
    let ink = GProfileInk::new(colors, 1.);
    let ground = GProfileGround::Plain {
        surface: colors.surface,
        tint: colors.accent,
    };
    one(
        "Card",
        div().relative().w(px(320.)).h(px(360.)).child(
            GProfileCard::new("profile", 320., 1., ground, colors.surface)
                .picture(face("Marie Curie", 80.), colors.surface)
                .mark(Some(GProfileMark::Presence(
                    "Online".into(),
                    colors.success,
                )))
                .child(ink.heading("Marie Curie"))
                .child(ink.caption("Physicist and chemist"))
                .child(ink.section("About", 12.))
                .child(ink.body("Works in the laboratory by the river.")),
        ),
    )
    .with(
        "Reply",
        column(320.).child(GProfileReply::new("reply", reply, ink).on_send("Send", |_, _, _| {})),
    )
}

fn story(window: &mut Window, cx: &mut App) -> Variants {
    let reply = field("story-reply", window, cx, |input| {
        input.placeholder("Answer")
    });
    let head = story_head(
        face("Marie Curie", 32.),
        "Marie Curie",
        "2 h ago",
        story_button("story-close", "x", "Close"),
    );
    one(
        "Card",
        GStoryCard::new("story", GChartColor::Violet.on(cx))
            .words("A long day in the laboratory")
            .lines(3, 1)
            .head(head)
            .foot(story_note("12 views")),
    )
    .with(
        "Reply",
        div()
            .w(px(360.))
            .p(px(16.))
            .rounded(px(tokens::radius::GLASS))
            .bg(stage::ground())
            .child(GStoryReply::new(reply)),
    )
    .with(
        "Views",
        div()
            .w(px(360.))
            .p(px(16.))
            .rounded(px(tokens::radius::GLASS))
            .bg(stage::ground())
            .child(GStoryViews::new("No view yet").person(
                face("Paul Langevin", 32.),
                "Paul Langevin",
                "10:24",
            )),
    )
    .with(
        "People",
        row()
            .child(
                GStoryPerson::new("mine", "You", "Your story", face("Marie Curie", 56.)).add(
                    "add",
                    "Add",
                    true,
                    |_, _, _| {},
                ),
            )
            .child(GStoryPerson::new(
                "paul",
                "Paul",
                "Paul's story",
                face("Paul Langevin", 56.),
            )),
    )
}
