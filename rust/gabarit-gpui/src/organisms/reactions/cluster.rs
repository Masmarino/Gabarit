use crate::button::ClickHandler;
use crate::keyboard::GReachable;
use crate::motion;
use crate::theme::{ActiveTheme, alpha};
use crate::tooltip::GTooltip;
use gpui::{
    Animation, AnimationExt, AnyElement, App, ClickEvent, Div, IntoElement, ParentElement,
    RenderOnce, Role, SharedString, Styled, Window, div, prelude::*, px,
};
use std::rc::Rc;

pub const REACTION: f32 = 30.;

const STEP: f32 = 22.;

pub struct GReaction {
    pub key: SharedString,
    pub picture: AnyElement,
    pub mine: bool,
    pub fresh: bool,
}

#[derive(IntoElement)]
pub struct GReactionCluster {
    id: SharedString,
    label: SharedString,
    mine: bool,
    reactions: Vec<GReaction>,
    over: Option<AnyElement>,
    click: Option<ClickHandler>,
}

impl GReactionCluster {
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        mine: bool,
        reactions: Vec<GReaction>,
    ) -> Self {
        GReactionCluster {
            id: id.into(),
            label: label.into(),
            mine,
            reactions,
            over: None,
            click: None,
        }
    }

    pub fn over(mut self, over: Option<impl IntoElement>) -> Self {
        self.over = over.map(|o| o.into_any_element());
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

pub(crate) fn drop_in(
    fresh: bool,
    key: impl Into<SharedString>,
    element: Div,
    cx: &App,
) -> AnyElement {
    if !fresh {
        return element.into_any_element();
    }
    let reduced = motion::reduced(cx);
    let animation = if reduced {
        Animation::new(motion::REDUCED)
    } else {
        let (duration, curve) = motion::spring_curve(motion::BOUNCY);
        Animation::new(duration).with_easing(curve)
    };
    element
        .with_animation(key.into(), animation, move |element, t| {
            let element = element.opacity(t.clamp(0., 1.));
            if reduced {
                element
            } else {
                element.top(px(-10. * (1. - t)))
            }
        })
        .into_any_element()
}

impl RenderOnce for GReactionCluster {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let mine = self.mine;
        let width = REACTION + self.reactions.len().saturating_sub(1) as f32 * STEP;
        let label = self.label.clone();
        let id = self.id.clone();
        let bubbles: Vec<AnyElement> = self
            .reactions
            .into_iter()
            .enumerate()
            .rev()
            .map(|(rank, reaction)| {
                let shift = rank as f32 * STEP;
                let x = if mine {
                    width - REACTION - shift
                } else {
                    shift
                };
                let (ground, edge) = if reaction.mine {
                    (alpha(colors.accent, 0.85), alpha(colors.accent, 0.9))
                } else {
                    (colors.surface, colors.hairline)
                };
                let dot = |size: f32, out: (f32, f32)| {
                    div()
                        .absolute()
                        .size(px(size))
                        .rounded_full()
                        .bg(ground)
                        .bottom(px(-out.1))
                        .when(mine, |dot| dot.right(px(-out.0)))
                        .when(!mine, |dot| dot.left(px(-out.0)))
                };
                let bubble = div()
                    .absolute()
                    .left(px(x))
                    .top_0()
                    .size(px(REACTION))
                    .child(dot(4., (7., 8.)))
                    .child(dot(8., (3., 3.)).border_1().border_color(edge))
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .size(px(REACTION))
                            .rounded_full()
                            .bg(ground)
                            .border_1()
                            .border_color(edge)
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(reaction.picture),
                    );
                let key = SharedString::from(format!("{id}-{}", reaction.key));
                drop_in(reaction.fresh, key, bubble, cx)
            })
            .collect();
        div()
            .id(self.id)
            .role(Role::Button)
            .aria_label(self.label)
            .reachable(cx)
            .absolute()
            .top(px(-20.))
            .w(px(width))
            .h(px(REACTION))
            .when(mine, |row| row.left(px(8. - width)))
            .when(!mine, |row| row.right(px(8. - width)))
            .cursor_pointer()
            .tooltip(move |_, cx| cx.new(|_| GTooltip::new(label.clone())).into())
            .when_some(self.click, |row, click| {
                row.on_click(move |event, window, cx| click(event, window, cx))
            })
            .children(bubbles)
            .children(self.over)
    }
}
