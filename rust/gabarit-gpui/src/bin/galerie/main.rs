#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod atoms;
mod foundations;
mod gallery;
mod journal;
mod kit;
mod layouts;
mod measure;
mod molecules;
mod options;
mod organisms;
mod pages;

use std::time::Instant;

use gabarit_gpui::{GAppearance, GAssets, open_window, theme};
use gpui::{
    AnyView, App, Bounds, KeyBinding, TitlebarOptions, Window, WindowBounds, WindowOptions, point,
    prelude::*, px, size,
};

use gallery::{FocusNext, FocusPrevious, Gallery, Quit};
use journal::say;
use measure::{Measure, milliseconds};
use options::Options;

const WIDTH: f32 = 1180.;

fn window_options(height: f32, cx: &App) -> WindowOptions {
    let bounds = Bounds::centered(None, size(px(WIDTH), px(height)), cx);
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(size(px(760.), px(480.))),
        titlebar: Some(TitlebarOptions {
            title: Some("Gabarit".into()),
            appears_transparent: true,
            traffic_light_position: Some(point(px(18.), px(18.))),
        }),
        ..Default::default()
    }
}

fn dress(options: &Options, window: &mut Window, cx: &mut App) {
    match (options.ground, options.appearance) {
        (Some(ground), _) => gallery::wear(Some(ground), GAppearance::Dark, cx),
        (None, Some(appearance)) => theme::set_appearance(appearance, cx),
        (None, None) => theme::follow_system_appearance(window, cx),
    }
}

fn content(options: &Options, window: &mut Window, cx: &mut App) -> AnyView {
    if options.measure_list {
        return cx.new(|_| Measure::new()).into();
    }
    let gallery = cx.new(|cx| Gallery::new(options, cx));
    let focus = gallery.read(cx).focus.clone();
    window.focus(&focus, cx);
    gallery.into()
}

fn main() {
    let launched = Instant::now();
    let args: Vec<String> = std::env::args().collect();
    let options = Options::read(&args);
    journal::open(options.journal.as_deref());
    gpui_platform::application()
        .with_assets(GAssets)
        .run(move |cx: &mut App| {
            gabarit_gpui::init(cx);
            cx.bind_keys([
                KeyBinding::new(gabarit_gpui::secondary!("q"), Quit, None),
                KeyBinding::new("tab", FocusNext, None),
                KeyBinding::new("shift-tab", FocusPrevious, None),
            ]);
            cx.on_window_closed(|cx, _| {
                if cx.windows().is_empty() {
                    cx.quit();
                }
            })
            .detach();
            open_window(
                window_options(options.height, cx),
                move |window, cx| {
                    dress(&options, window, cx);
                    if options.measure_start {
                        window.on_next_frame(move |_, cx| {
                            say(&format!(
                                "first frame: {:.1} ms after the start of main",
                                milliseconds(launched.elapsed())
                            ));
                            cx.quit();
                        });
                    }
                    let view = content(&options, window, cx);
                    cx.new(|_| Root(view))
                },
                |window, _| {
                    window.expect("the window opens");
                },
                cx,
            );
            cx.activate(true);
        });
}

struct Root(AnyView);

impl Render for Root {
    fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
        self.0.clone()
    }
}
