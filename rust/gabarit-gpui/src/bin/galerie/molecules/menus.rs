use crate::kit::*;

const HERE: Level = Level::Molecules;

pub const ENTRIES: &[Entry] = &[
    Entry::new(HERE, "Menu", &["GMenu", "GMenuItem"], menu_page),
    Entry::new(
        HERE,
        "Context menu",
        &["GContextMenu", "GSpotlight"],
        context_menu,
    ),
    Entry::new(
        HERE,
        "Menu button",
        &["GMenuButton", "GMenuPlacement"],
        menu_button,
    ),
    Entry::new(HERE, "Hover card", &["GHoverCard"], hover_card_page),
];

fn actions(close: GMenuClose) -> GMenu {
    let item = |id: &'static str, title: &'static str, symbol: &'static str| {
        let close = close.clone();
        GMenuItem::new(id, title)
            .icon(symbol)
            .on_click(move |_, window, cx| close(window, cx))
    };
    GMenu::new()
        .item(item("reply", "Reply", "arrow-bend-up-left").shortcut("secondary-r"))
        .item(item("copy", "Copy", "copy").shortcut("secondary-c"))
        .item(
            GMenuItem::new("more", "More")
                .icon("dots-three")
                .submenu(|close, _, _| {
                    GMenu::new().item(
                        GMenuItem::new("pin", "Pin")
                            .icon("push-pin")
                            .on_click(move |_, window, cx| close(window, cx)),
                    )
                }),
        )
        .separator()
        .item(item("delete", "Delete", "trash").destructive())
}

fn menu_page(_: &mut Window, _: &mut App) -> Variants {
    one(
        "Shortcuts, a detail, a row pointed at, a row that is off",
        GMenu::new()
            .item(
                GMenuItem::new("edit", "Edit")
                    .icon("pencil-simple")
                    .detail("14:32")
                    .shortcut("secondary-e"),
            )
            .item(
                GMenuItem::new("reply", "Reply")
                    .icon("arrow-bend-up-left")
                    .shortcut("secondary-r")
                    .preview(Some(GPointer::Hover)),
            )
            .item(
                GMenuItem::new("copy", "Copy")
                    .icon("copy")
                    .shortcut("secondary-c"),
            )
            .item(GMenuItem::new("pin", "Pin").icon("push-pin").disabled(true))
            .separator()
            .item(
                GMenuItem::new("delete", "Delete")
                    .icon("trash")
                    .destructive(),
            ),
    )
    .with(
        "A section, choices, a submenu",
        GMenu::new()
            .section("My status")
            .item(GMenuItem::new("online", "Online").checked(true))
            .item(GMenuItem::new("away", "Away").checked(false))
            .separator()
            .item(
                GMenuItem::new("roles", "Roles")
                    .icon("user")
                    .submenu(|_, _, _| GMenu::new()),
            ),
    )
}

fn context_menu(_: &mut Window, cx: &mut App) -> Variants {
    let place = |text: &'static str, cx: &App| {
        relief::card(px(tokens::radius::GLASS), cx)
            .w(px(320.))
            .h(px(90.))
            .flex()
            .items_center()
            .justify_center()
            .child(words(text, cx))
    };
    one(
        "Right-click",
        GContextMenu::new("plain", place("Right-click here", cx), |close, _, _| {
            actions(close)
        }),
    )
    .with(
        "Right-click, with what was clicked kept in sight",
        GContextMenu::new("spotlight", place("Right-click here", cx), |close, _, _| {
            actions(close)
        })
        .spotlight(GSpotlight::new(move |_, cx| {
            place("Right-click here", cx).into_any_element()
        })),
    )
}

fn menu_button(_: &mut Window, _: &mut App) -> Variants {
    let placed = |id: &'static str, title: &'static str, placement: GMenuPlacement| {
        GMenuButton::new(
            id,
            GButton::new(SharedString::from(format!("{id}-face")), title),
            |close, _, _| actions(close),
        )
        .placement(placement)
    };
    one(
        "Placements",
        row()
            .child(placed("below", "Below", GMenuPlacement::Below))
            .child(placed(
                "below-right",
                "Below, right",
                GMenuPlacement::BelowRight,
            ))
            .child(placed("above", "Above", GMenuPlacement::Above))
            .child(placed(
                "above-right",
                "Above, right",
                GMenuPlacement::AboveRight,
            ))
            .child(placed(
                "above-center",
                "Above, centred",
                GMenuPlacement::AboveCenter,
            )),
    )
}

fn hover_card_page(window: &mut Window, cx: &mut App) -> Variants {
    let open = state("hover-card", false, window, cx);
    let shown = *open.read(cx);
    let turn = open.clone();
    let card = shown.then(|| {
        GHoverCard::new(
            "card",
            Bounds::new(point(px(480.), px(260.)), size(px(120.), px(32.))),
        )
        .width(240.)
        .child(words("What an app says about the thing pointed at.", cx))
    });
    one(
        "Shown beside what is pointed at",
        div()
            .child(
                GButton::new("hover-card-button", if shown { "Hide" } else { "Show" })
                    .on_click(move |_, _, cx| put(&turn, !shown, cx)),
            )
            .children(card),
    )
}
