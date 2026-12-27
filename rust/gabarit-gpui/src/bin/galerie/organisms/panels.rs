use crate::kit::*;

const HERE: Level = Level::Organisms;

pub const ENTRIES: &[Entry] = &[
    Entry::new(
        HERE,
        "Command palette",
        &["GCommandPalette", "GCommand"],
        palette,
    ),
    Entry::new(
        HERE,
        "Form",
        &["GForm", "GFormSection", "GFormButtons"],
        form_page,
    ),
    Entry::new(HERE, "Popover", &["GPopover", "GPopoverRow"], popover_page),
    Entry::new(HERE, "Sheet", &["GSheet", "GSheetTitle"], sheet_page),
    Entry::new(HERE, "Toast", &["GToastCenter", "GToastView"], toast_page),
];

fn palette(window: &mut Window, cx: &mut App) -> Variants {
    let query = field("palette", window, cx, |input| {
        input.placeholder("Search or run")
    });
    let scroll = state("palette-scroll", ScrollHandle::new(), window, cx);
    let scroll = scroll.read(cx).clone();
    let active = state("palette-active", SharedString::from("new"), window, cx);
    let shown = active.read(cx).clone();
    let command = |id: &'static str,
                   title: &'static str,
                   symbol: &'static str,
                   keys: Option<&'static str>| GCommand {
        id: id.into(),
        title: title.into(),
        detail: None,
        icon: symbol,
        shortcut: keys.map(Into::into),
    };
    one(
        "Point at a line",
        frame(560., 380., cx).child(
            GCommandPalette::new(query, scroll)
                .section(
                    "Messages",
                    vec![
                        command("new", "New message", "note-pencil", Some("⌘N")),
                        command("search", "Search", "magnifying-glass", None),
                    ],
                )
                .section(
                    "Window",
                    vec![command("settings", "Settings", "gear-six", Some("⌘,"))],
                )
                .active(Some(shown))
                .escape("Esc", "Close")
                .on_point(move |id, _, _, cx| put(&active, id.clone(), cx)),
        ),
    )
}

fn form_page(window: &mut Window, cx: &mut App) -> Variants {
    let name = field("form-name", window, cx, |input| input.with_text("Marie"));
    let on = state("form-toggle", true, window, cx);
    let shown = *on.read(cx);
    one(
        "Sections",
        column(560.).child(
            GForm::new("form")
                .title("Profile", "What the others see.")
                .static_layout()
                .section(
                    GFormSection::new()
                        .header("You")
                        .row(GTextField::new("Name", name)),
                )
                .section(
                    GFormSection::new()
                        .header("Privacy")
                        .header_icon("lock")
                        .footer("You can change it later.")
                        .row(
                            GToggle::new("visible", "Visible to everyone", shown)
                                .on_change(set(&on)),
                        )
                        .menu(GMenuRow::new("blocked", "Blocked people").value("2"))
                        .button(
                            GFormRowButton::new("delete", "Delete my account")
                                .icon("trash")
                                .destructive(),
                        ),
                ),
        ),
    )
    .with(
        "Buttons",
        column(560.).child(GFormButtons::new([
            GButton::new("cancel", "Cancel"),
            GButton::new("save", "Save").primary(),
        ])),
    )
}

fn popover_page(_: &mut Window, _: &mut App) -> Variants {
    one(
        "Title and rows",
        div().relative().w(px(320.)).child(
            GPopover::new("popover", 300.)
                .title("In the call")
                .detail("Two people")
                .child(GPopoverRow::new("marie", "Marie Curie", "Speaking").place(0, 2))
                .child(GPopoverRow::new("paul", "Paul Langevin", "Muted").place(1, 2)),
        ),
    )
}

fn sheet_page(window: &mut Window, cx: &mut App) -> Variants {
    let open = state("sheet", false, window, cx);
    let shown = *open.read(cx);
    let (close, reopen) = (open.clone(), open);
    let sheet = GSheet::new(
        "sheet",
        "New space",
        "A place to share with a few people.",
        move |_, _, cx| put(&close, false, cx),
    )
    .width(400.)
    .child(
        GForm::new("sheet-form")
            .static_layout()
            .on_glass()
            .section(GFormSection::new().row(GToggle::new(
                "invitation",
                "By invitation only",
                true,
            )))
            .section(GFormSection::new().bare(form::sheet_button("create", "Create"))),
    );
    let place = frame(560., 420., cx);
    one(
        "Over its window",
        if shown {
            place.child(sheet)
        } else {
            place.flex().items_center().justify_center().child(
                GButton::new("open", "Open").on_click(move |_, _, cx| put(&reopen, true, cx)),
            )
        },
    )
    .with(
        "Title",
        column(420.).child(
            GSheetTitle::new("New space", "A place to share.")
                .back(|_, _, _| {})
                .on_close(|_, _, _| {}),
        ),
    )
}

fn toast_page(window: &mut Window, cx: &mut App) -> Variants {
    let center = window.use_keyed_state("toasts", cx, |_, _| GToastCenter::new());
    let show = center.clone();
    one("Plain", toast::GToastView::new("Link copied", "link"))
        .with(
            "With an action",
            toast::GToastView::new("Message deleted", "trash").action(GButton::new("undo", "Undo")),
        )
        .with(
            "In its place, for a moment",
            frame(560., 160., cx)
                .flex()
                .items_center()
                .justify_center()
                .child(GButton::new("show", "Show").on_click(move |_, _, cx| {
                    show.update(cx, |center, cx| center.show("Link copied", "link", cx));
                }))
                .child(center),
        )
}
