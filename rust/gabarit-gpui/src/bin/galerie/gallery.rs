use gabarit_gpui::tokens::{GGroundSpec, grounds, spacing, text};
use gpui::{Context, FocusHandle, actions};

use super::kit::*;
use super::options::Options;
use super::{atoms, foundations, layouts, molecules, organisms, pages};

actions!(galerie, [Quit, FocusNext, FocusPrevious]);

const SIDEBAR: f32 = 250.;
const HEADER_MARGIN: f32 = if cfg!(target_os = "macos") { 84. } else { 16. };

pub fn entries() -> Vec<&'static Entry> {
    let groups = [
        foundations::GROUPS,
        atoms::GROUPS,
        molecules::GROUPS,
        organisms::GROUPS,
        &[layouts::ENTRIES],
        &[pages::ENTRIES],
    ];
    let mut entries: Vec<_> = groups
        .into_iter()
        .flatten()
        .flat_map(|group| group.iter())
        .collect();
    entries.sort_by_key(|entry| entry.name);
    entries
}

#[derive(Clone, Copy, PartialEq)]
enum Look {
    Light,
    Dark,
    Black,
    Ambiance(usize),
}

fn ambiances() -> impl Iterator<Item = &'static GGroundSpec> {
    grounds::ALL
        .iter()
        .filter(|spec| !["light", "dark", "black"].contains(&spec.name))
}

impl Look {
    fn of(cx: &App) -> Self {
        let name = cx.theme().ground.name;
        match (name, ambiances().position(|spec| spec.name == name)) {
            (_, Some(index)) => Look::Ambiance(index),
            ("black", _) => Look::Black,
            _ if cx.theme().is_dark() => Look::Dark,
            _ => Look::Light,
        }
    }

    fn put_on(self, cx: &mut App) {
        match self {
            Look::Light => wear(None, GAppearance::Light, cx),
            Look::Dark => wear(None, GAppearance::Dark, cx),
            Look::Black => wear(Some(grounds::BLACK), GAppearance::Dark, cx),
            Look::Ambiance(index) => wear(ambiances().nth(index).copied(), GAppearance::Dark, cx),
        }
    }
}

/// A ground is worn with its own accent.
pub fn wear(ground: Option<GGroundSpec>, appearance: GAppearance, cx: &mut App) {
    theme::set_ground(ground, appearance, cx);
    theme::set_accent(ground.and_then(|spec| grounds::accent(spec.name)), cx);
}

pub struct Gallery {
    entries: Vec<&'static Entry>,
    open: &'static Entry,
    search: Entity<GTextInput>,
    pub focus: FocusHandle,
}

impl Gallery {
    pub fn new(options: &Options, cx: &mut Context<Self>) -> Self {
        let entries = entries();
        let wanted = options.page.as_deref().unwrap_or("button");
        let open = entries
            .iter()
            .find(|entry| entry.slug() == wanted)
            .unwrap_or_else(|| panic!("no page named {wanted}"));
        let search = cx.new(|cx| GTextInput::new(cx).placeholder("Search a component"));
        cx.observe(&search, |_, _, cx| cx.notify()).detach();
        Gallery {
            open,
            entries,
            search,
            focus: cx.focus_handle(),
        }
    }

    fn sidebar(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let query = self.search.read(cx).text().to_owned();
        let clear = self.search.clone();
        let groups: Vec<_> = Level::ALL
            .into_iter()
            .filter_map(|level| {
                let rows: Vec<_> = self
                    .entries
                    .iter()
                    .filter(|entry| entry.level == level && entry.matches(&query))
                    .map(|entry| self.link(entry, cx))
                    .collect();
                (!rows.is_empty()).then(|| {
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .child(GGroupLabel::new(level.title()))
                        .children(rows)
                })
            })
            .collect();
        let nothing = groups.is_empty();
        div()
            .flex()
            .flex_col()
            .flex_none()
            .w(px(SIDEBAR))
            .h_full()
            .child(div().p(px(spacing::SM)).child(
                GSearchField::new("search", self.search.clone()).on_clear("Clear", move |_, cx| {
                    clear.update(cx, |input, cx| input.set_text("", cx))
                }),
            ))
            .child(
                scroll::scroll_area("components")
                    .flex_1()
                    .min_h_0()
                    .px(px(spacing::XS))
                    .pb(px(spacing::MD))
                    .flex()
                    .flex_col()
                    .gap(px(spacing::SM))
                    .children(groups)
                    .children(
                        nothing
                            .then(|| words("No component has this name.", cx).p(px(spacing::SM))),
                    ),
            )
    }

    fn link(&self, entry: &'static Entry, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let chosen = self.open.name == entry.name;
        press::row(entry.name, entry.name, tokens::radius::ROW, chosen, cx)
            .flex_none()
            .px(px(spacing::SM))
            .py(px(6.))
            .g_text(text::BODY)
            .text_color(cx.theme().colors.text_primary)
            .child(entry.name)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.open = entry;
                cx.notify();
            }))
    }

    fn controls(&self, cx: &App) -> impl IntoElement + use<> {
        let look = Look::of(cx);
        let own = match look {
            Look::Light => 0,
            Look::Dark => 1,
            Look::Black => 2,
            Look::Ambiance(_) => usize::MAX,
        };
        let swatches = ambiances().enumerate().map(|(index, spec)| {
            let color = theme::hsla(spec.stops[0]);
            GColorSwatch::new(spec.name, spec.name, Some(color))
                .size(20.)
                .selected(look == Look::Ambiance(index))
                .on_click(move |_, _, cx| Look::Ambiance(index).put_on(cx))
        });
        let modes = [
            ("Light", Look::Light),
            ("Dark", Look::Dark),
            ("Black", Look::Black),
        ];
        div()
            .flex()
            .items_center()
            .gap(px(spacing::MD))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::XS))
                    .children(swatches),
            )
            .child(
                div()
                    .flex()
                    .gap(px(spacing::XXS))
                    .children(modes.into_iter().enumerate().map(|(index, (name, look))| {
                        GChip::new(name, name)
                            .selected(own == index)
                            .on_click(move |_, _, cx| look.put_on(cx))
                    })),
            )
    }

    fn page(&self, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
        let colors = cx.theme().colors;
        let variants = (self.open.draw)(window, cx);
        let shown = variants
            .0
            .into_iter()
            .enumerate()
            .map(|(index, (title, example))| {
                div()
                    .id(("variant", index))
                    .flex()
                    .flex_col()
                    .items_start()
                    .gap(px(spacing::SM))
                    .w_full()
                    .child(
                        div()
                            .g_text(text::SUBHEADLINE)
                            .text_color(colors.text_secondary)
                            .child(title),
                    )
                    .child(example)
            });
        scroll::scroll_area(self.open.name)
            .size_full()
            .p(px(spacing::XL))
            .flex()
            .flex_col()
            .gap(px(spacing::XXL))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(spacing::XXS))
                    .child(
                        div()
                            .g_text(text::TITLE)
                            .text_color(colors.text_primary)
                            .child(self.open.name),
                    )
                    .child(
                        div()
                            .g_text(text::MONO)
                            .text_color(colors.text_discret)
                            .child(self.open.shows.join("  ")),
                    ),
            )
            .children(shown)
    }
}

impl Render for Gallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let page = self.page(window, cx).into_any_element();
        let root = div()
            .id("gallery")
            .track_focus(&self.focus)
            .on_action(|_: &Quit, _, cx| cx.quit())
            .on_action(|_: &FocusNext, window, cx| window.focus_next(cx))
            .on_action(|_: &FocusPrevious, window, cx| window.focus_prev(cx))
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .font_family(theme::family(tokens::GFamily::Text))
            .text_color(cx.theme().colors.text_primary)
            .child(GGround::new().absolute().top_0().left_0().size_full())
            .child(
                GWindowHeader::new("Gabarit")
                    .subtitle("GPUI")
                    .leading(HEADER_MARGIN)
                    .window_title_bar()
                    .trailing(self.controls(cx)),
            )
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .child(self.sidebar(cx))
                    .child(div().flex_1().min_w_0().h_full().child(page)),
            );
        window_frame(root, window, cx)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use gpui::TestAppContext;

    use super::*;

    #[gpui::test]
    fn every_page_draws(cx: &mut TestAppContext) {
        cx.update(gabarit_gpui::init);
        let window = cx.add_window(|_, cx| Gallery::new(&Options::read(&[]), cx));
        for entry in entries() {
            window
                .update(cx, |gallery, _, cx| {
                    gallery.open = entry;
                    cx.notify();
                })
                .unwrap_or_else(|error| panic!("{}: {error}", entry.name));
            cx.run_until_parked();
        }
    }

    #[test]
    fn a_name_opens_one_page() {
        let slugs: HashSet<_> = entries().iter().map(|entry| entry.slug()).collect();
        assert_eq!(slugs.len(), entries().len());
    }
}
