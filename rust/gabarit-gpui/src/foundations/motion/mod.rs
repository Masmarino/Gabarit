mod leaving;
mod pointer;
mod spec;
#[cfg(test)]
mod tests;
mod transitions;

pub use leaving::GLeaving;
pub(crate) use pointer::{fade_color, fading_layer, on_press, use_hover, use_press};
pub use spec::{
    BOUNCY, EXIT, GMotion, GROUND, NORMAL, PAGE, QUICK, REDUCED, SHARED, SLOW, SNAPPY, SPRING,
    ease_out, reduced, set_reduce_motion, spring, spring_curve,
};
pub use transitions::{GMotionExt, spring_to};
