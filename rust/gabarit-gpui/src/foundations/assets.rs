use std::borrow::Cow;

use gpui::{AssetSource, Hsla, Pixels, SharedString, Styled, Svg, svg};

macro_rules! icons {
    ($($name:literal),* $(,)?) => {
        &[$(($name, include_bytes!(concat!("../../icons/", $name, ".svg")))),*]
    };
}

const ICONS: &[(&str, &[u8])] = icons![
    "address-book",
    "airplay",
    "app-window",
    "archive",
    "arrow-bend-double-up-left",
    "arrow-bend-up-left",
    "arrow-bend-up-right",
    "arrow-circle-down",
    "arrow-circle-down-fill",
    "arrow-circle-up-fill",
    "arrow-down",
    "arrow-left",
    "arrow-square-out",
    "arrow-up",
    "arrow-up-right",
    "arrows-clockwise",
    "arrows-in",
    "arrows-left-right",
    "arrows-out",
    "arrows-out-simple",
    "at",
    "battery-high",
    "bell",
    "bell-slash",
    "book-open",
    "brain",
    "calendar",
    "calendar-check",
    "camera",
    "caret-double-down",
    "caret-down",
    "caret-left",
    "caret-right",
    "caret-up-down",
    "chat-circle",
    "chats",
    "chats-circle",
    "check",
    "check-circle",
    "check-circle-fill",
    "check-square-fill",
    "checks",
    "circle",
    "circle-fill",
    "circle-half",
    "clipboard-text",
    "clock",
    "clock-counter-clockwise",
    "cloud",
    "cloud-fill",
    "cloud-fog-fill",
    "cloud-lightning-fill",
    "cloud-moon-fill",
    "cloud-rain",
    "cloud-rain-fill",
    "cloud-snow-fill",
    "cloud-sun",
    "code",
    "code-block",
    "coffee",
    "compass",
    "copy",
    "cpu",
    "crown",
    "crown-simple",
    "desktop",
    "device-mobile",
    "device-tablet",
    "dots-three",
    "download-simple",
    "drop",
    "ear",
    "ear-slash",
    "envelope",
    "envelope-open",
    "envelope-simple",
    "eraser",
    "exclamation-mark",
    "export",
    "eye",
    "eye-slash",
    "fan",
    "file-pdf",
    "file-text",
    "files",
    "fire",
    "flag",
    "flag-fill",
    "folder",
    "funnel",
    "game-controller",
    "gauge",
    "gavel",
    "gear-six",
    "gift",
    "git-branch",
    "globe",
    "graphics-card",
    "hammer",
    "hand",
    "hard-drives",
    "hash",
    "headphones",
    "heart",
    "heart-fill",
    "highlighter",
    "hourglass",
    "identification-card",
    "image",
    "info",
    "key",
    "keyboard",
    "laptop",
    "lightning",
    "link",
    "list-bullets",
    "list-checks",
    "list-numbers",
    "lock",
    "magnifying-glass",
    "magnifying-glass-minus",
    "magnifying-glass-plus",
    "map-pin",
    "megaphone",
    "memory",
    "microphone",
    "microphone-slash",
    "microphone-stage",
    "minus",
    "minus-circle",
    "monitor",
    "monitor-arrow-up",
    "moon",
    "moon-fill",
    "moon-stars",
    "moon-stars-fill",
    "music-note",
    "music-note-fill",
    "music-notes",
    "navigation-arrow-fill",
    "note",
    "note-pencil",
    "notebook",
    "palette",
    "paper-plane-right",
    "paper-plane-tilt",
    "paperclip",
    "pause",
    "pause-fill",
    "pencil-simple",
    "phone",
    "phone-disconnect",
    "phone-x",
    "play",
    "play-fill",
    "playlist",
    "plugs",
    "plus",
    "prohibit",
    "push-pin",
    "push-pin-fill",
    "qr-code",
    "question",
    "queue",
    "quotes",
    "radio",
    "repeat",
    "repeat-once",
    "robot",
    "rocket-launch",
    "scroll",
    "seal",
    "seal-check",
    "seal-check-fill",
    "seal-fill",
    "share-fat",
    "shield",
    "shield-check",
    "shield-warning",
    "shopping-cart",
    "shuffle",
    "sign-in",
    "sign-out",
    "skip-back-fill",
    "skip-forward-fill",
    "smiley",
    "smiley-sticker",
    "smiley-wink",
    "solid-bell",
    "solid-bolt",
    "solid-bubble",
    "solid-camera",
    "solid-cup",
    "solid-fast-forward",
    "solid-gauge",
    "solid-person",
    "solid-rewind",
    "solid-sliders",
    "solid-tray",
    "sparkle",
    "sparkle-fill",
    "speaker-high",
    "speaker-high-fill",
    "speaker-slash",
    "square",
    "squares-four",
    "stack",
    "star",
    "star-fill",
    "sticker",
    "stop-fill",
    "sun",
    "sun-fill",
    "sun-horizon",
    "table",
    "terminal-window",
    "text-b",
    "text-h",
    "text-italic",
    "text-strikethrough",
    "text-underline",
    "thermometer",
    "timer",
    "translate",
    "trash",
    "tray",
    "user",
    "user-circle",
    "user-minus",
    "user-plus",
    "users",
    "users-three",
    "video-camera",
    "video-camera-slash",
    "vinyl-record",
    "warning",
    "warning-circle",
    "waveform",
    "wifi-high",
    "wind",
    "window-close",
    "window-maximize",
    "window-minimize",
    "x",
    "x-bold",
    "x-circle",
];

macro_rules! weather {
    ($($name:literal),* $(,)?) => {
        &[$((concat!("weather-", $name), include_bytes!(concat!("../../weather/", $name, ".svg")))),*]
    };
}

/// The parts a weather symbol is laid from, each in its colour.
const WEATHER: &[(&str, &[u8])] = weather![
    "bolt",
    "cloud",
    "cloud-behind",
    "drops",
    "flakes",
    "mist",
    "moon",
    "moon-behind",
    "sun",
    "sun-behind",
];

fn drawings() -> impl Iterator<Item = &'static (&'static str, &'static [u8])> {
    ICONS.iter().chain(WEATHER)
}

pub struct GAssets;

impl AssetSource for GAssets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        let name = path
            .strip_prefix("icons/")
            .and_then(|file| file.strip_suffix(".svg"));
        Ok(name
            .and_then(|name| drawings().find(|(icon, _)| *icon == name))
            .map(|(_, bytes)| Cow::Borrowed(*bytes)))
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<SharedString>> {
        Ok(drawings()
            .map(|(name, _)| SharedString::from(format!("icons/{name}.svg")))
            .filter(|file| file.starts_with(path))
            .collect())
    }
}

pub fn icon(name: &str, size: Pixels, color: Hsla) -> Svg {
    svg()
        .path(SharedString::from(format!("icons/{name}.svg")))
        .size(size)
        .flex_none()
        .text_color(color)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_is_an_svg_named_once() {
        for (index, (name, bytes)) in drawings().enumerate() {
            assert!(
                std::str::from_utf8(bytes).is_ok_and(|text| text.starts_with("<svg")),
                "{name}"
            );
            assert!(
                drawings().skip(index + 1).all(|(other, _)| other != name),
                "{name} twice"
            );
        }
    }
}
