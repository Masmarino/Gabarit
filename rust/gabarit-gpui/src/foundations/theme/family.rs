use gpui::{FontWeight, SharedString, Styled, px};

use crate::tokens::{self, GTextStyle, GWeight};

static FAMILIES: std::sync::RwLock<Option<(&'static str, &'static str)>> =
    std::sync::RwLock::new(None);

pub fn set_families(families: Option<(&'static str, &'static str)>) {
    *FAMILIES.write().unwrap_or_else(|e| e.into_inner()) = families;
}

pub(crate) fn families_replaced() -> bool {
    FAMILIES.read().unwrap_or_else(|e| e.into_inner()).is_some()
}

pub fn family(family: tokens::GFamily) -> &'static str {
    let families = *FAMILIES.read().unwrap_or_else(|e| e.into_inner());
    match (family, families) {
        (tokens::GFamily::Text, Some((text, _))) => text,
        (tokens::GFamily::Display, Some((_, display))) => display,
        _ => family.name(),
    }
}

pub trait GTextExt: Styled + Sized {
    fn g_text(self, style: GTextStyle) -> Self {
        self.font_family(SharedString::new_static(family(style.family)))
            .font_weight(weight(style.weight))
            .text_size(px(style.desktop))
            .line_height(px(style.desktop * tokens::LINE_HEIGHT))
    }
}

impl<T: Styled> GTextExt for T {}

pub fn weight(weight: GWeight) -> FontWeight {
    match weight {
        GWeight::Regular => FontWeight::NORMAL,
        GWeight::Medium => FontWeight::MEDIUM,
        GWeight::Semibold => FontWeight::SEMIBOLD,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reading_font_replaces_text_and_titles_but_not_code() {
        use tokens::GFamily::{Display, Mono, Text};
        set_families(Some(("Reading", "Reading Narrow")));
        let replaced = [family(Text), family(Display), family(Mono)];
        set_families(None);
        assert_eq!(replaced, ["Reading", "Reading Narrow", Mono.name()]);
        assert_eq!(family(Text), Text.name());
        assert!(!families_replaced());
    }
}
