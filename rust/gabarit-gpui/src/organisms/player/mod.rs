mod mini;
mod now_playing;
mod scrubber;
mod toggle;

pub use mini::{GMiniPlayer, transport};
pub use now_playing::{GNowPlaying, GPlayingTitle};
pub use scrubber::GScrubber;
pub use toggle::{GPlayerNote, GPlayerToggle};
