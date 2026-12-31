use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    AnyElement, App, ClickEvent, ElementId, FocusHandle, IntoElement, KeyDownEvent, ParentElement,
    RenderOnce, Role, SharedString, Styled, Window, anchored, deferred, div, point, prelude::*, px,
};

use crate::button::{ClickHandler, GCloseButton};
use crate::foundations::form_metrics as metrics;
use crate::glass::{GGlassDensity, GMaterial, glass_on};
use crate::icon_button::GIconButton;
use crate::motion::{GMotion, GMotionExt};
use crate::theme::{ActiveTheme, GTextExt};
use crate::tokens::{radius, text};

#[derive(IntoElement)]
pub struct GSheetTitle {
    title: SharedString,
    summary: SharedString,
    close: SharedString,
    back_label: SharedString,
    back: Option<ClickHandler>,
    on_close: Option<ClickHandler>,
}

impl GSheetTitle {
    pub fn new(title: impl Into<SharedString>, summary: impl Into<SharedString>) -> Self {
        GSheetTitle {
            title: title.into(),
            summary: summary.into(),
            close: "Cancel".into(),
            back_label: "Back".into(),
            back: None,
            on_close: None,
        }
    }

    pub fn close_label(mut self, label: impl Into<SharedString>) -> Self {
        self.close = label.into();
        self
    }

    pub fn back_label(mut self, label: impl Into<SharedString>) -> Self {
        self.back_label = label.into();
        self
    }

    pub fn back(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.back = Some(Rc::new(handler));
        self
    }

    pub fn on_close(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for GSheetTitle {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let back = self.back.map(|handler| {
            GIconButton::new("g-sheet-back", "caret-left", self.back_label.clone())
                .size(30.)
                .on_click(move |event, window, cx| handler(event, window, cx))
        });
        let close = GCloseButton::new("g-sheet-close").label(self.close.clone());
        let close = match self.on_close {
            Some(handler) => close.on_click(move |event, window, cx| handler(event, window, cx)),
            None => close,
        };
        div()
            .flex()
            .items_start()
            .gap(px(16.))
            .w_full()
            .px(px(metrics::SHEET_MARGIN))
            .pt(px(22.))
            .pb(px(8.))
            .children(back)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .gap(px(4.))
                    .child(
                        div()
                            .id("g-sheet-heading")
                            .role(Role::Heading)
                            .aria_level(1)
                            .aria_label(self.title.clone())
                            .g_text(text::TITLE)
                            .text_color(colors.text_primary)
                            .line_clamp(2)
                            .child(gpui::Text::new_inaccessible(self.title)),
                    )
                    .child(
                        div()
                            .g_text(text::CALLOUT)
                            .text_color(colors.text_discret)
                            .child(self.summary),
                    ),
            )
            .child(close)
    }
}

#[derive(IntoElement)]
pub struct GSheet {
    id: ElementId,
    title: GSheetTitle,
    ground: Option<AnyElement>,
    content: AnyElement,
    on_close: ClickHandler,
    width: f32,
    closing: bool,
}

impl GSheet {
    pub fn new(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        summary: impl Into<SharedString>,
        on_close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        let on_close: ClickHandler = Rc::new(on_close);
        let close = on_close.clone();
        GSheet {
            id: id.into(),
            title: GSheetTitle::new(title, summary)
                .on_close(move |event, window, cx| close(event, window, cx)),
            ground: None,
            content: div().into_any_element(),
            on_close,
            width: 520.,
            closing: false,
        }
    }

    pub fn close_label(mut self, label: impl Into<SharedString>) -> Self {
        self.title = self.title.close_label(label);
        self
    }

    pub fn back_label(mut self, label: impl Into<SharedString>) -> Self {
        self.title = self.title.back_label(label);
        self
    }

    pub fn back(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.title = self.title.back(handler);
        self
    }

    /// Laid behind the title and the content; it carries the sheet's radius itself.
    pub fn ground(mut self, ground: impl IntoElement) -> Self {
        self.ground = Some(ground.into_any_element());
        self
    }

    pub fn child(mut self, content: impl IntoElement) -> Self {
        self.content = content.into_any_element();
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn closing(mut self, closing: bool) -> Self {
        self.closing = closing;
        self
    }
}

impl RenderOnce for GSheet {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let named =
            |name: &'static str| ElementId::NamedChild(Arc::new(self.id.clone()), name.into());
        let focus = window.use_keyed_state(named("focus"), cx, |window, cx| {
            let handle: FocusHandle = cx.focus_handle();
            window.focus(&handle, cx);
            handle
        });
        let focus = focus.read(cx).clone();
        let (escape, outside) = (self.on_close.clone(), self.on_close.clone());
        let name = self.title.title.clone();
        let panel = glass_on(
            div(),
            GMaterial::content(GGlassDensity::Thick),
            px(radius::GLASS),
            cx,
        )
        .id(named("panel"))
        .track_focus(&focus)
        .role(Role::Dialog)
        .aria_label(name)
        .occlude()
        .flex()
        .flex_col()
        .w(px(self.width))
        .max_h_full()
        .overflow_hidden()
        .text_color(colors.text_primary)
        .on_key_down(move |event: &KeyDownEvent, window, cx| {
            if event.keystroke.key == "escape" {
                escape(&ClickEvent::default(), window, cx);
                cx.stop_propagation();
            }
        })
        .children(self.ground)
        .child(self.title)
        .child(div().flex_1().min_h_0().child(self.content));
        let panel = panel.g_presence(
            named("presence"),
            self.closing,
            GMotion::present(),
            GMotion::rise(10.),
            window,
            cx,
        );
        let veil = crate::ground::sheet_veil(named("veil"), self.closing, window, cx);
        let size = window.viewport_size();
        let closing = self.closing;
        deferred(
            anchored().position(point(px(0.), px(0.))).child(
                div()
                    .id(named("window"))
                    .relative()
                    .w(size.width)
                    .h(size.height)
                    .occlude()
                    .flex()
                    .flex_col()
                    .items_center()
                    .pt(px(40.))
                    .pb(px(40.))
                    .when(!closing, |this| {
                        this.on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                            outside(&ClickEvent::default(), window, cx)
                        })
                    })
                    .child(veil)
                    .child(panel),
            ),
        )
        .with_priority(1)
    }
}
