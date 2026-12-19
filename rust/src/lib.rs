//! `dateme` — a recurrence / scheduling engine.
//!
//! Pure datetime math: given a [`Schedule`] (a frequency in an IANA timezone,
//! plus optional calendar overlays, a makeup strategy, and start/end bounds),
//! compute the instants a recurring event fires:
//!
//! - [`Schedule::next`] / [`Schedule::previous`] — the single next/previous
//!   occurrence.
//! - [`Schedule::until`] / [`Schedule::since`] — the ascending/descending series
//!   between two instants.
//! - [`Schedule::upcoming`] — the next `n` occurrences.
//!
//! Calendars are abstracted behind [`CalendarProvider`] so the engine is unit
//! testable with fakes; the `calendars` feature supplies built-in US-federal /
//! NYSE holiday calendars.

mod calendar;
mod engine;
#[cfg(feature = "calendars")]
mod holidays;
mod schedule;

pub use calendar::{Calendar, CalendarProvider, NoCalendars};
pub use engine::{OccurrenceTrace, QueryError};
pub use schedule::{
    CalendarId, CalendarSpec, Frequency, Makeup, MakeupDirection, MakeupFailure, MonthDay, Nth,
    NthWeekday, Overlay, OverlayAny, OverlayCalendar, OverlayRule, Schedule, ScheduleError,
    WeekdayMakeup,
};

#[cfg(feature = "calendars")]
pub use calendar::DefaultCalendars;

#[cfg(test)]
mod tests;
