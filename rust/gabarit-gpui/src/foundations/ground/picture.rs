// GPUI blurs nothing behind an element: the glass paints its part of a ground picture blurred once, in Rust.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

use gpui::{Pixels, RenderImage};
use image::{Frame, RgbaImage};

use super::{GBackdrop, GGroundPaint};
use crate::tokens::{GRgba, glass};

const LONG_SIDE: usize = 640;
const NOMINAL_WINDOW: f32 = 1200.0;
const KEPT: usize = 48;

type Key = (u64, GBackdrop, u32);

thread_local! {
    static PICTURES: RefCell<HashMap<Key, Arc<RenderImage>>> = RefCell::new(HashMap::new());
}

pub fn picture(
    ground: &GGroundPaint,
    backdrop: GBackdrop,
    size: gpui::Size<Pixels>,
) -> Arc<RenderImage> {
    let (width, height) = (size.width.as_f32().max(1.), size.height.as_f32().max(1.));
    let aspect = ((width / height) * 20.).round().clamp(4., 80.) as u32;
    let key = (ground.key(), backdrop, aspect);
    if let Some(found) = PICTURES.with(|p| p.borrow().get(&key).cloned()) {
        return found;
    }
    let ratio = aspect as f32 / 20.;
    let (w, h) = if ratio >= 1. {
        (
            LONG_SIDE,
            ((LONG_SIDE as f32 / ratio).round() as usize).max(1),
        )
    } else {
        (
            ((LONG_SIDE as f32 * ratio).round() as usize).max(1),
            LONG_SIDE,
        )
    };
    let mut pixels = draw(ground, w, h);
    let scale = LONG_SIDE as f32 / NOMINAL_WINDOW;
    match backdrop {
        GBackdrop::Sharp => {}
        GBackdrop::Blurred => {
            blur(&mut pixels, w, h, glass::BLUR_CONTENT * scale);
            saturate(&mut pixels, glass::SATURATION_CONTENT);
        }
    }
    let image = to_gpui(&pixels, w, h);
    PICTURES.with(|p| {
        let mut p = p.borrow_mut();
        if p.len() >= KEPT {
            p.clear();
        }
        p.insert(key, image.clone());
    });
    image
}

type Rgb = [f32; 3];

fn rgb(c: GRgba) -> Rgb {
    [c.red, c.green, c.blue]
}

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t)
}

pub fn draw(ground: &GGroundPaint, width: usize, height: usize) -> Vec<Rgb> {
    let spec = &ground.spec;
    let (w, h) = (width as f32, height as f32);
    let angle = spec.angle.to_radians();
    let (dx, dy) = (angle.sin(), -angle.cos());
    let length = (w * dx).abs() + (h * dy).abs();
    let stops: Vec<Rgb> = spec.stops.iter().map(|s| rgb(*s)).collect();
    let corners = spec.corners().map(|c| c.map(rgb));
    let segments = (stops.len().max(2) - 1) as f32;
    let light = &spec.light;
    let (lx, ly, radius) = (light.x * w, light.y * h, (light.radius * w.max(h)).max(1.));
    let light_colour = rgb(light.color);
    let veil = (rgb(ground.veil), ground.veil.alpha);
    let mut pixels = Vec::with_capacity(width * height);
    for y in 0..height {
        let fy = y as f32 + 0.5;
        for x in 0..width {
            let fx = x as f32 + 0.5;
            let t = (((fx - w / 2.) * dx + (fy - h / 2.) * dy) / length + 0.5).clamp(0., 1.);
            let mut colour = if let Some([a, b, c, d]) = corners {
                mix(mix(a, b, fx / w), mix(c, d, fx / w), fy / h)
            } else if stops.len() == 1 {
                stops[0]
            } else {
                let place = t * segments;
                let index = (place.floor() as usize).min(stops.len() - 2);
                mix(stops[index], stops[index + 1], place - index as f32)
            };
            let distance = ((fx - lx).powi(2) + (fy - ly).powi(2)).sqrt();
            let wash = light.strength * (1. - distance / radius).max(0.);
            colour = mix(colour, light_colour, wash);
            colour = mix(colour, veil.0, veil.1);
            pixels.push(colour);
        }
    }
    pixels
}

fn blur(pixels: &mut [Rgb], width: usize, height: usize, sigma: f32) {
    let radius = (((4. * sigma * sigma + 1.).sqrt() - 1.) / 2.)
        .round()
        .max(1.) as usize;
    let mut line = Vec::new();
    for _ in 0..3 {
        for y in 0..height {
            line.clear();
            line.extend_from_slice(&pixels[y * width..(y + 1) * width]);
            box_pass(&line, radius, |x, c| pixels[y * width + x] = c);
        }
        for x in 0..width {
            line.clear();
            line.extend((0..height).map(|y| pixels[y * width + x]));
            box_pass(&line, radius, |y, c| pixels[y * width + x] = c);
        }
    }
}

fn box_pass(line: &[Rgb], radius: usize, mut write: impl FnMut(usize, Rgb)) {
    let n = line.len();
    let at = |i: isize| line[i.clamp(0, n as isize - 1) as usize];
    let r = radius as isize;
    let size = (2 * radius + 1) as f32;
    let mut sum = [0.0f32; 3];
    for i in -r..=r {
        let p = at(i);
        sum = [sum[0] + p[0], sum[1] + p[1], sum[2] + p[2]];
    }
    for i in 0..n as isize {
        write(i as usize, sum.map(|v| v / size));
        let (add, remove) = (at(i + r + 1), at(i - r));
        sum = [0, 1, 2].map(|c| sum[c] + add[c] - remove[c]);
    }
}

fn saturate(pixels: &mut [Rgb], s: f32) {
    for p in pixels.iter_mut() {
        let [r, g, bl] = *p;
        let out = [
            (0.213 + 0.787 * s) * r + (0.715 - 0.715 * s) * g + (0.072 - 0.072 * s) * bl,
            (0.213 - 0.213 * s) * r + (0.715 + 0.285 * s) * g + (0.072 - 0.072 * s) * bl,
            (0.213 - 0.213 * s) * r + (0.715 - 0.715 * s) * g + (0.072 + 0.928 * s) * bl,
        ];
        *p = out.map(|v| v.clamp(0., 1.));
    }
}

fn to_gpui(pixels: &[Rgb], width: usize, height: usize) -> Arc<RenderImage> {
    let mut bytes = Vec::with_capacity(width * height * 4);
    for (index, [r, g, b]) in pixels.iter().enumerate() {
        let mut n = (index as u32).wrapping_mul(0x9E37_79B9);
        n ^= n >> 15;
        n = n.wrapping_mul(0x85EB_CA6B);
        n ^= n >> 13;
        let dither = (n & 0xFF) as f32 / 256. - 0.498;
        let byte = |v: f32| (v * 255. + dither).round().clamp(0., 255.) as u8;
        bytes.extend_from_slice(&[byte(*b), byte(*g), byte(*r), 255]);
    }
    let image = RgbaImage::from_raw(width as u32, height as u32, bytes)
        .expect("the bytes of the ground's picture");
    Arc::new(RenderImage::new(vec![Frame::new(image)]))
}
