use gpui::{Hsla, Rgba};

use crate::tokens::GRgba;

pub fn hsla(color: GRgba) -> Hsla {
    Rgba {
        r: color.red,
        g: color.green,
        b: color.blue,
        a: color.alpha,
    }
    .into()
}

pub fn mix(color: Hsla, other: Hsla, amount: f32) -> Hsla {
    let a = color.to_rgb();
    let b = other.to_rgb();
    let t = amount.clamp(0.0, 1.0);
    Rgba {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: a.a + (b.a - a.a) * t,
    }
    .into()
}

pub fn alpha(color: Hsla, opacity: f32) -> Hsla {
    Hsla {
        a: color.a * opacity,
        ..color
    }
}

pub fn legible_on(ground: Hsla) -> Hsla {
    let rgb = |color: Hsla| {
        let c = color.to_rgb();
        [f64::from(c.r), f64::from(c.g), f64::from(c.b)]
    };
    if crate::tone::contrast([1.; 3], rgb(ground)) >= 4.5 {
        white(1.)
    } else {
        black(1.)
    }
}

pub fn white(opacity: f32) -> Hsla {
    Hsla {
        h: 0.0,
        s: 0.0,
        l: 1.0,
        a: opacity,
    }
}

pub fn black(opacity: f32) -> Hsla {
    Hsla {
        h: 0.0,
        s: 0.0,
        l: 0.0,
        a: opacity,
    }
}
