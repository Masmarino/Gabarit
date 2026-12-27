use crate::media_button::GMediaButton;
use crate::stage;
use crate::theme::black;
use gpui::SharedString;

pub const CONTROL: f32 = 52.;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GCallControl {
    On,
    Off,
    Leave,
}

pub fn call_control(
    id: impl Into<gpui::ElementId>,
    icon: &'static str,
    label: impl Into<SharedString>,
    look: GCallControl,
) -> GMediaButton {
    let (ground, ink) = match look {
        GCallControl::On => (stage::ink(), stage::ground()),
        GCallControl::Off => (stage::raised(), stage::ink()),
        GCallControl::Leave => (stage::stop_fill(), gpui::white()),
    };
    GMediaButton::new(id, icon, label)
        .size(CONTROL, 19.)
        .radius(12.)
        .colors(ground, ink)
        .hover(ground.opacity(0.85))
        .on_dark()
}

pub fn overlay_control(
    id: impl Into<gpui::ElementId>,
    icon: &'static str,
    label: impl Into<SharedString>,
) -> GMediaButton {
    GMediaButton::new(id, icon, label)
        .colors(stage::veil(0.75), stage::ink())
        .hover(stage::veil(0.9))
        .on_dark()
}

pub fn screen_control(
    id: impl Into<gpui::ElementId>,
    icon: &'static str,
    label: impl Into<SharedString>,
) -> GMediaButton {
    GMediaButton::new(id, icon, label)
        .size(40., 16.)
        .radius(8.)
        .colors(black(0.55), gpui::white())
        .on_dark()
}
