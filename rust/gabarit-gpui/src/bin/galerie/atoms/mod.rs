mod actions;
mod inputs;
mod marks;
mod media;
mod shapes;

use super::kit::Entry;

pub const GROUPS: &[&[Entry]] = &[
    actions::ENTRIES,
    inputs::ENTRIES,
    marks::ENTRIES,
    media::ENTRIES,
    shapes::ENTRIES,
];
