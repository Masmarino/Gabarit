mod card;
mod ink;
mod reply;

use crate::tokens::radius;

pub use card::{GProfileCard, GProfileGround, GProfileMark, menu_face};
pub use ink::GProfileInk;
pub use reply::GProfileReply;

pub(crate) const BANNER: f32 = 112.;

pub const PICTURE: f32 = 84.;

pub const PICTURE_TOP: f32 = BANNER - PICTURE + 46.;

pub const PICTURE_LEFT: f32 = 14.;

pub const RADIUS: f32 = radius::XXXL;
