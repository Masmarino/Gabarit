mod band;
mod event;
mod month;
mod time_grid;

use gpui::{App, Window};
use std::rc::Rc;

pub use band::{GBandButton, GViewSwitch};
pub use event::{GAgendaRow, GCalendarEvent};
pub use month::{GMonthDay, GMonthGrid, GWeekdays};
pub use time_grid::{GTimeDay, GTimeGrid, HOUR};

type OnPick = Rc<dyn Fn(usize, &mut Window, &mut App)>;

pub(crate) const EVENT: f32 = 22.;
