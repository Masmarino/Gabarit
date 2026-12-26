//! What a button does, told by its colour under the pointer: its text reads on it.

use gabarit_gpui::theme::{hsla, legible_on};
use gabarit_gpui::tokens::{DARK, LIGHT};
use gabarit_gpui::tone::contrast;
use gpui::Hsla;

fn rgb(color: Hsla) -> [f64; 3] {
    let c = color.to_rgb();
    [f64::from(c.r), f64::from(c.g), f64::from(c.b)]
}

#[test]
fn confirming_and_removing_read_under_the_pointer() {
    for set in [LIGHT, DARK] {
        for ground in [hsla(set.success), hsla(set.error)] {
            let ink = legible_on(ground);
            assert!(contrast(rgb(ink), rgb(ground)) >= 4.5, "{ground:?}");
        }
    }
}
