use std::rc::Rc;

use gpui::{
    App, ClickEvent, ElementId, FontWeight, Hsla, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, StyleRefinement, Styled, Toggled, Window, div, prelude::*, px,
};

use crate::assets::icon;
use crate::button::ClickHandler;
use crate::hover::GHover;
use crate::keyboard::{GReachable, focus_ring_on_dark};
use crate::stage;
use crate::theme::GTextExt;
use crate::tokens::text;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum GStageTone {
    #[default]
    Neutral,
    Go,
    Stop,
}

impl GStageTone {
    fn ground(self) -> Hsla {
        match self {
            GStageTone::Neutral => stage::edge(),
            GStageTone::Go => stage::live_fill(),
            GStageTone::Stop => stage::stop_fill(),
        }
    }
}

#[derive(IntoElement)]
pub struct GStageButton {
    id: ElementId,
    icon: &'static str,
    label: SharedString,
    said: Option<SharedString>,
    tone: GStageTone,
    stacked: bool,
    large: bool,
    click: Option<ClickHandler>,
    style: StyleRefinement,
}

impl GStageButton {
    pub fn new(
        id: impl Into<ElementId>,
        icon: &'static str,
        label: impl Into<SharedString>,
    ) -> Self {
        GStageButton {
            id: id.into(),
            icon,
            label: label.into(),
            said: None,
            tone: GStageTone::Neutral,
            stacked: false,
            large: false,
            click: None,
            style: StyleRefinement::default(),
        }
    }

    pub fn said(mut self, said: impl Into<SharedString>) -> Self {
        self.said = Some(said.into());
        self
    }

    pub fn tone(mut self, tone: GStageTone) -> Self {
        self.tone = tone;
        self
    }

    pub fn stacked(mut self) -> Self {
        self.stacked = true;
        self
    }

    pub fn large(mut self) -> Self {
        self.large = true;
        self
    }

    pub fn on_click(
        mut self,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.click = Some(Rc::new(click));
        self
    }
}

impl Styled for GStageButton {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for GStageButton {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let ground = self.tone.ground();
        let mut button = div()
            .id(self.id)
            .role(Role::Button)
            .aria_label(self.said.unwrap_or_else(|| self.label.clone()))
            .reachable_with(focus_ring_on_dark())
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(10.))
            .bg(ground)
            .cursor_pointer()
            .map(|button| {
                if self.large {
                    button.gap(px(8.)).min_h(px(46.)).px(px(18.)).hover_dim()
                } else {
                    button
                        .gap(px(6.))
                        .px(px(14.))
                        .py(px(if self.stacked { 14. } else { 9. }))
                        .hover_veil_of(ground.opacity(0.85))
                }
            })
            .when(self.stacked, |button| button.flex_1().flex_col())
            .when_some(self.click, |button, click| {
                button.on_click(move |event, window, cx| click(event, window, cx))
            })
            .child(icon(
                self.icon,
                px(if self.large { 16. } else { 15. }),
                gpui::white(),
            ))
            .child(
                div()
                    .g_text(if self.large {
                        text::BODY
                    } else {
                        text::CALLOUT
                    })
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(gpui::white())
                    .child(self.label),
            );
        button.style().refine(&self.style);
        button
    }
}

type OnTab = Rc<dyn Fn(usize, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct GStageTabs {
    tabs: Vec<(&'static str, SharedString)>,
    chosen: usize,
    change: OnTab,
}

impl GStageTabs {
    pub fn new(
        tabs: Vec<(&'static str, SharedString)>,
        chosen: usize,
        change: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        GStageTabs {
            tabs,
            chosen,
            change: Rc::new(change),
        }
    }
}

impl RenderOnce for GStageTabs {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let chosen = self.chosen;
        div()
            .flex()
            .gap(px(4.))
            .p(px(3.))
            .rounded(px(10.))
            .bg(stage::raised())
            .children(self.tabs.into_iter().enumerate().map(|(at, (id, label))| {
                let change = self.change.clone();
                div()
                    .id(id)
                    .role(Role::Tab)
                    .aria_label(label.clone())
                    .aria_selected(at == chosen)
                    .reachable_with(focus_ring_on_dark())
                    .flex_1()
                    .flex()
                    .justify_center()
                    .py(px(6.))
                    .rounded(px(8.))
                    .g_text(text::CALLOUT)
                    .text_color(if at == chosen {
                        stage::ink()
                    } else {
                        stage::ink_3()
                    })
                    .when(at == chosen, |tab| tab.bg(stage::edge()))
                    .cursor_pointer()
                    .on_click(move |_, window, cx| change(at, window, cx))
                    .child(label)
            }))
    }
}

#[derive(IntoElement)]
pub struct GStagePill {
    id: ElementId,
    icon: &'static str,
    label: SharedString,
    chosen: bool,
    click: Option<ClickHandler>,
}

impl GStagePill {
    pub fn new(
        id: impl Into<ElementId>,
        icon: &'static str,
        label: impl Into<SharedString>,
        chosen: bool,
    ) -> Self {
        GStagePill {
            id: id.into(),
            icon,
            label: label.into(),
            chosen,
            click: None,
        }
    }

    pub fn on_click(
        mut self,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.click = Some(Rc::new(click));
        self
    }
}

impl RenderOnce for GStagePill {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let (ground, ink) = if self.chosen {
            (stage::ink(), stage::ground())
        } else {
            (stage::raised(), stage::ink())
        };
        div()
            .id(self.id)
            .role(Role::Tab)
            .aria_label(self.label.clone())
            .aria_selected(self.chosen)
            .reachable_with(focus_ring_on_dark())
            .flex()
            .items_center()
            .gap(px(6.))
            .px(px(12.))
            .py(px(6.))
            .rounded_full()
            .bg(ground)
            .cursor_pointer()
            .when_some(self.click, |pill, click| {
                pill.on_click(move |event, window, cx| click(event, window, cx))
            })
            .child(icon(self.icon, px(12.), ink))
            .child(stage::one_line(self.label, text::CAPTION, ink, true))
    }
}

#[derive(IntoElement)]
pub struct GStageSwitch {
    id: ElementId,
    icon: &'static str,
    label: SharedString,
    detail: SharedString,
    on: bool,
    click: Option<ClickHandler>,
}

impl GStageSwitch {
    pub fn new(
        id: impl Into<ElementId>,
        icon: &'static str,
        label: impl Into<SharedString>,
        detail: impl Into<SharedString>,
        on: bool,
    ) -> Self {
        GStageSwitch {
            id: id.into(),
            icon,
            label: label.into(),
            detail: detail.into(),
            on,
            click: None,
        }
    }

    pub fn on_click(
        mut self,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.click = Some(Rc::new(click));
        self
    }
}

impl RenderOnce for GStageSwitch {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let on = self.on;
        div()
            .id(self.id)
            .role(Role::Switch)
            .aria_label(self.label.clone())
            .aria_toggled(if on { Toggled::True } else { Toggled::False })
            .reachable_with(focus_ring_on_dark())
            .flex()
            .items_center()
            .gap(px(10.))
            .rounded(px(8.))
            .cursor_pointer()
            .when_some(self.click, |row, click| {
                row.on_click(move |event, window, cx| click(event, window, cx))
            })
            .child(icon(
                self.icon,
                px(16.),
                if on { stage::live() } else { stage::ink_3() },
            ))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .g_text(text::CALLOUT)
                            .text_color(stage::ink())
                            .child(self.label),
                    )
                    .child(
                        div()
                            .g_text(text::CAPTION)
                            .text_color(stage::ink_3())
                            .child(self.detail),
                    ),
            )
            .child(
                div()
                    .flex_none()
                    .w(px(38.))
                    .h(px(22.))
                    .p(px(2.))
                    .rounded_full()
                    .bg(if on {
                        stage::live_fill()
                    } else {
                        stage::edge()
                    })
                    .flex()
                    .when(on, |track| track.justify_end())
                    .child(div().size(px(18.)).rounded_full().bg(gpui::white())),
            )
    }
}
