mod chat;
mod choices;
mod files;
mod menus;
mod messages;
mod rows;
mod surfaces;

use super::kit::Entry;

pub const GROUPS: &[&[Entry]] = &[
    chat::ENTRIES,
    choices::ENTRIES,
    files::ENTRIES,
    menus::ENTRIES,
    messages::ENTRIES,
    rows::ENTRIES,
    surfaces::ENTRIES,
];
