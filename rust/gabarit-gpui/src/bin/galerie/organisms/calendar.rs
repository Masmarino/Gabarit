use crate::kit::*;

const HERE: Level = Level::Organisms;

pub const ENTRIES: &[Entry] = &[
    Entry::new(HERE, "Calendar band", &["GViewSwitch", "GBandButton"], band),
    Entry::new(
        HERE,
        "Calendar event",
        &["GCalendarEvent", "GAgendaRow"],
        event,
    ),
    Entry::new(
        HERE,
        "Month grid",
        &["GMonthGrid", "GMonthDay", "GWeekdays"],
        month,
    ),
    Entry::new(HERE, "Time grid", &["GTimeGrid", "GTimeDay"], time_grid),
];

const WEEK: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

fn band(window: &mut Window, cx: &mut App) -> Variants {
    let view = state("view", 1usize, window, cx);
    let shown = *view.read(cx);
    one(
        "Live",
        row()
            .child(
                GViewSwitch::new("views", shown, move |index, _, cx| put(&view, index, cx))
                    .view("Day")
                    .view("Week")
                    .view("Month"),
            )
            .child(GBandButton::new("today", "Today", |_, _, _| {})),
    )
}

fn event(_: &mut Window, cx: &mut App) -> Variants {
    let colors = cx.theme().colors;
    one(
        "In a grid",
        column(180.)
            .child(GCalendarEvent::new("lunch", "Lunch", colors.accent).time(Some("12:30")))
            .child(GCalendarEvent::new("birthday", "Birthday", colors.success)),
    )
    .with(
        "In the agenda",
        column(420.)
            .child(GAgendaRow::new("agenda-lunch", "12:30", "Lunch", colors.accent).place("Café"))
            .child(GAgendaRow::new(
                "agenda-call",
                "15:00",
                "Call Paul",
                colors.warning,
            )),
    )
}

fn month(_: &mut Window, cx: &mut App) -> Variants {
    let colors = cx.theme().colors;
    let grid = (0..35).fold(GMonthGrid::new(WEEK), |grid, at| {
        let number = at - 1;
        let inside = (1..=31).contains(&number);
        let shown = if inside {
            number
        } else {
            (number + 30) % 31 + 1
        };
        let mut day = GMonthDay::new(
            ("day", at as usize),
            shown.to_string(),
            number == 14,
            inside,
            |_, _, _| {},
        );
        if number == 9 {
            day = day.event(GCalendarEvent::new("month-lunch", "Lunch", colors.accent));
        }
        if number == 14 {
            day = day
                .event(GCalendarEvent::new("month-call", "Call", colors.warning))
                .more(Some("2 more"));
        }
        grid.day(day)
    });
    one("Weekdays", column(640.).child(GWeekdays::new(WEEK))).with(
        "A month",
        div().flex().flex_col().w_full().h(px(460.)).child(grid),
    )
}

fn time_grid(window: &mut Window, cx: &mut App) -> Variants {
    let scroll = window.use_keyed_state("hours", cx, |_, _| {
        let scroll = ScrollHandle::new();
        scroll.set_offset(point(px(0.), px(-420.)));
        scroll
    });
    let scroll = scroll.read(cx).clone();
    let colors = cx.theme().colors;
    let days = ["Mon 12", "Tue 13", "Wed 14"]
        .into_iter()
        .enumerate()
        .map(|(index, name)| {
            let (name, number) = name.split_once(' ').unwrap_or((name, ""));
            GTimeDay::new(("time-day", index), name, number, index == 1)
                .now((index == 1).then_some(11.4))
        });
    let mut days: Vec<GTimeDay> = days.collect();
    let last = days
        .pop()
        .map(|day| day.all_day(GCalendarEvent::new("trip", "Trip", colors.success)));
    let mut grid = GTimeGrid::new("time-grid", &scroll, "All day", |hour| format!("{hour}:00"));
    for (index, day) in days.into_iter().enumerate() {
        grid = grid.day(if index == 0 {
            day.event(
                9.,
                10.5,
                (0, 2),
                GCalendarEvent::new("lesson", "Lesson", colors.accent).time(Some("9:00")),
            )
            .event(
                9.5,
                11.,
                (1, 2),
                GCalendarEvent::new("visit", "Visit", colors.warning).time(Some("9:30")),
            )
        } else {
            day.event(
                13.,
                14.,
                (0, 1),
                GCalendarEvent::new("lunch", "Lunch", colors.accent).time(Some("13:00")),
            )
        });
    }
    if let Some(day) = last {
        grid = grid.day(day);
    }
    one(
        "Three days",
        div().flex().flex_col().w_full().h(px(480.)).child(grid),
    )
}
