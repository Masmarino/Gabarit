mod assistant;
mod calendar;
mod call;
mod chart;
mod composer;
mod lists;
mod media;
mod navigation;
mod panels;
mod people;
mod weather;

pub use lists::long_list_page;

use super::kit::Entry;

pub const GROUPS: &[&[Entry]] = &[
    assistant::ENTRIES,
    calendar::ENTRIES,
    call::ENTRIES,
    chart::ENTRIES,
    composer::ENTRIES,
    lists::ENTRIES,
    media::ENTRIES,
    navigation::ENTRIES,
    panels::ENTRIES,
    people::ENTRIES,
    weather::ENTRIES,
];
