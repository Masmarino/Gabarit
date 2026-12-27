mod behaviours;
mod looks;

use super::kit::Entry;

pub const GROUPS: &[&[Entry]] = &[behaviours::ENTRIES, looks::ENTRIES];
