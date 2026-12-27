use gpui::{
    App, Bounds, IntoElement, RenderOnce, Styled, Window, black, canvas, fill, point, px, size,
    white,
};

#[derive(IntoElement)]
pub struct GQrCode {
    modules: Vec<bool>,
    width: usize,
    size: f32,
    radius: f32,
}

impl GQrCode {
    pub fn new(modules: Vec<bool>, width: usize) -> Self {
        GQrCode {
            modules,
            width,
            size: 200.,
            radius: 0.,
        }
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }
}

impl RenderOnce for GQrCode {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let (modules, width, radius) = (self.modules, self.width, self.radius);
        canvas(
            |_, _, _| {},
            move |bounds, _, window, _| {
                window.paint_quad(fill(bounds, white()).corner_radii(px(radius)));
                let step = f32::from(bounds.size.width) / (width as f32 + 8.);
                for (at, _) in modules.iter().enumerate().filter(|(_, dark)| **dark) {
                    let (x, y) = ((at % width) as f32 + 4., (at / width) as f32 + 4.);
                    let origin = point(
                        bounds.origin.x + px(x * step),
                        bounds.origin.y + px(y * step),
                    );
                    let module = Bounds::new(origin, size(px(step + 0.4), px(step + 0.4)));
                    window.paint_quad(fill(module, black()));
                }
            },
        )
        .size(px(self.size))
    }
}
