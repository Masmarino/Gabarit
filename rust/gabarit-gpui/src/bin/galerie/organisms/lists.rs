use crate::kit::*;
use gabarit_gpui::mail_row::{folded_mail, mail_row};

const HERE: Level = Level::Organisms;

pub const ENTRIES: &[Entry] = &[
    Entry::new(
        HERE,
        "Channel row",
        &["GChannelRow", "GVoicePresenceRow", "GPersonRow"],
        channel,
    ),
    Entry::new(
        HERE,
        "Conversation row",
        &["GConversationRow", "GConversationTile"],
        conversation_page,
    ),
    Entry::new(HERE, "Inset list", &["GInsetList"], inset),
    Entry::new(HERE, "Invitation card", &["GInvitationCard"], invitation),
    Entry::new(HERE, "Long list", &["GLongList"], long),
    Entry::new(
        HERE,
        "Mail row",
        &["GMailSummary", "mail_row", "folded_mail"],
        mail,
    ),
];

const AUTHORS: [&str; 4] = [
    "Marie Curie",
    "Paul Langevin",
    "Irène Joliot",
    "Pierre Curie",
];
const LINES: [&str; 5] = [
    "The samples are ready.",
    "Every message is kept until your phone reads it, and nothing is lost when the network drops for a while.",
    "On my way.",
    "Family 👨‍👩‍👧‍👦, flag 🇫🇷, accents: même hors ligne.",
    "I leave them on the bench, next to the window. Take the blue box first, then the notes under it, and close the door when you go: the cat comes in otherwise, and nobody ever finds it before the evening.",
];

/// The same made-up conversation every time, with rows of one to several lines.
fn conversation(index: usize) -> GMessageRow {
    let author = |index: usize| AUTHORS[index / 3 * 7 % AUTHORS.len()];
    let minutes = index * 3;
    GMessageRow::new(
        index,
        author(index),
        format!("{:02}:{:02}", minutes / 60 % 24, minutes % 60),
        LINES[index * 7 % LINES.len()],
    )
    .grouped(index > 0 && author(index) == author(index - 1))
}

pub fn long_list_page(list: gpui::ListState) -> GLongList {
    GLongList::new("messages", list, |index, _, _| {
        conversation(index).into_any_element()
    })
    .label("Messages")
    .insets(px(6.), px(56.))
}

fn channel(window: &mut Window, cx: &mut App) -> Variants {
    let chosen = state("channel", 0usize, window, cx);
    let at = *chosen.read(cx);
    let channels = [
        ("general", "hash", false),
        ("news", "megaphone", true),
        ("voice", "speaker-high", false),
    ];
    one(
        "Channels, live",
        column(260.).children(channels.into_iter().enumerate().map(
            |(index, (name, symbol, news))| {
                let chosen = chosen.clone();
                GChannelRow::new(name, name, symbol)
                    .news(news)
                    .selected(at == index)
                    .on_click(move |_, _, cx| put(&chosen, index, cx))
            },
        )),
    )
    .with(
        "In a voice channel",
        column(260.)
            .child(
                GVoicePresenceRow::new("marie", "Marie Curie", face("Marie Curie", 24.))
                    .speaking(true),
            )
            .child(
                GVoicePresenceRow::new("paul", "Paul Langevin", face("Paul Langevin", 24.)).mark(
                    true,
                    "microphone-slash",
                    true,
                ),
            ),
    )
    .with(
        "People",
        column(320.)
            .child(
                GPersonRow::new(
                    "person-marie",
                    "Marie Curie",
                    "The samples are ready.",
                    "10:24",
                    face("Marie Curie", 36.),
                )
                .lively(true),
            )
            .child(
                GPersonRow::new(
                    "person-paul",
                    "Paul Langevin",
                    "On my way.",
                    "9:12",
                    face("Paul Langevin", 36.),
                )
                .selected(true),
            ),
    )
}

fn conversation_page(_: &mut Window, _: &mut App) -> Variants {
    let line = |id: &'static str, name: &'static str| {
        GConversationRow::new(id, name, "10:24")
            .leading(face(name, 44.))
            .preview("The samples are ready.")
    };
    one(
        "Rows",
        column(340.)
            .child(line("read", "Marie Curie"))
            .child(line("unread", "Paul Langevin").unread(3))
            .child(line("typing", "Irène Joliot").typing(Some("writes…")))
            .child(line("selected", "Pierre Curie").selected(true))
            .child(line("muted", "Laboratory").muted(true)),
    )
    .with(
        "Tiles",
        row()
            .child(GConversationTile::new(
                "tile",
                "Marie",
                face("Marie Curie", 56.),
                56.,
                (96., 104.),
            ))
            .child(
                GConversationTile::new(
                    "tile-unread",
                    "Paul",
                    face("Paul Langevin", 56.),
                    56.,
                    (96., 104.),
                )
                .unread(true),
            ),
    )
}

fn inset(window: &mut Window, cx: &mut App) -> Variants {
    let chosen = state("inset", 0usize, window, cx);
    let at = *chosen.read(cx);
    one(
        "Live",
        column(360.).child(
            GInsetList::new("inset")
                .rows(["Inbox", "Sent", "Trash"].map(|name| words(name, cx)))
                .selected(Some(at))
                .on_select(set(&chosen)),
        ),
    )
}

fn invitation(_: &mut Window, _: &mut App) -> Variants {
    one(
        "Waiting for an answer",
        column(420.).child(
            GInvitationCard::new("Lunch")
                .line("Tomorrow, 12:30 to 13:30")
                .line("Café")
                .note(Some("Marie invites you"))
                .child(
                    row()
                        .child(GButton::new("yes", "Accept").primary())
                        .child(GButton::new("no", "Decline")),
                ),
        ),
    )
    .with(
        "Cancelled",
        column(420.).child(
            GInvitationCard::new("Lunch")
                .line("Tomorrow, 12:30")
                .cancelled("Cancelled"),
        ),
    )
}

fn long(window: &mut Window, cx: &mut App) -> Variants {
    let list = state("long-list", GLongList::state(10_000, true), window, cx);
    let list = list.read(cx).clone();
    one(
        "10,000 messages",
        GGlass::regular()
            .w_full()
            .h(px(480.))
            .overflow_hidden()
            .child(long_list_page(list)),
    )
}

fn mail(_: &mut Window, cx: &mut App) -> Variants {
    let summary = || {
        GMailSummary::new(
            "Marie Curie",
            "The samples",
            "They are ready, on the bench next to the window.",
        )
    };
    one(
        "Rows",
        column(380.)
            .child(
                mail_row("unread", "Unread", false, cx).child(
                    summary()
                        .unread(true)
                        .avatar(face("Marie Curie", 32.))
                        .time("10:24", true),
                ),
            )
            .child(
                mail_row("chosen", "Chosen", true, cx)
                    .child(summary().starred(true).count(3).time("Mon", false)),
            ),
    )
    .with(
        "Folded in a thread",
        column(460.).child(folded_mail(
            "folded",
            face("Marie Curie", 28.),
            "Marie Curie",
            "They are ready",
            "10:24",
            false,
            true,
            cx,
        )),
    )
}
