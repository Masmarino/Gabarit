use gpui::{
    App, Hsla, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div, px,
};

use crate::assets::icon;
use crate::theme::{ActiveTheme, hsla, mix};
use crate::tokens::GRgba;

const SUN: u32 = 0xF5A623;
const MOON: u32 = 0x8F9BE0;
const WATER: u32 = 0x3B8EE0;
const WATER_ON_DARK: u32 = 0x5DB1FF;

/// The weather in colours, by the name of its symbol on Apple platforms (`cloud.sun.fill`, `sunset.fill`…).
#[derive(IntoElement)]
pub struct GWeatherSymbol {
    name: SharedString,
    size: f32,
    cloud: Option<Hsla>,
}

impl GWeatherSymbol {
    pub fn new(name: impl Into<SharedString>, size: f32) -> Self {
        GWeatherSymbol {
            name: name.into(),
            size,
            cloud: None,
        }
    }

    /// The colour of the clouds, on a ground that is not the page's.
    pub fn cloud(mut self, color: impl Into<Hsla>) -> Self {
        self.cloud = Some(color.into());
        self
    }
}

/// The parts from back to front, and whether they rise to leave room below.
fn parts(name: &str) -> (&'static [&'static str], bool) {
    let has = |part: &str| name.contains(part);
    match () {
        _ if has("sunrise") || has("sunset") => (&["sun-horizon"], false),
        _ if has("bolt") => (&["cloud-behind", "cloud", "bolt"], true),
        _ if has("snow") => (&["cloud-behind", "cloud", "flakes"], true),
        _ if has("rain") || has("drizzle") => (&["cloud-behind", "cloud", "drops"], true),
        _ if has("fog") => (&["cloud-behind", "cloud", "mist"], true),
        _ if has("cloud") && has("moon") => (&["moon-behind", "cloud"], false),
        _ if has("moon") => (&["moon"], false),
        _ if has("cloud") && has("sun") => (&["sun-behind", "cloud"], false),
        _ if has("cloud") => (&["cloud-behind", "cloud"], false),
        _ => (&["sun"], false),
    }
}

impl RenderOnce for GWeatherSymbol {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let dark = cx.theme().is_dark();
        let fixed = |hex: u32| hsla(GRgba::hex(hex));
        let cloud = self
            .cloud
            .unwrap_or_else(|| fixed(if dark { 0xA3AFC0 } else { 0x8B97A8 }));
        let (parts, raised) = parts(&self.name);
        let top = if raised { -self.size / 12. } else { 0. };
        div()
            .relative()
            .flex_none()
            .size(px(self.size))
            .children(parts.iter().map(|part| {
                let color = match *part {
                    "cloud" | "mist" => cloud,
                    "cloud-behind" => mix(cloud, gpui::white(), if dark { 0.25 } else { 0.42 }),
                    "drops" | "flakes" => fixed(if dark { WATER_ON_DARK } else { WATER }),
                    "moon" | "moon-behind" => fixed(MOON),
                    _ => fixed(SUN),
                };
                let name = match *part {
                    "sun-horizon" => "sun-horizon".to_owned(),
                    part => format!("weather-{part}"),
                };
                div()
                    .absolute()
                    .left(px(0.))
                    .top(px(top))
                    .child(icon(&name, px(self.size), color))
            }))
    }
}
