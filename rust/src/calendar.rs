//! Calendar abstraction. The engine is generic over date sets so it can be unit
//! tested with hand-built fakes and decoupled from any concrete holiday source.

use crate::schedule::CalendarId;
use chrono::NaiveDate;

/// A set of dates. `contains(d)` = "`d` is in this calendar's set".
pub trait Calendar {
    fn contains(&self, date: NaiveDate) -> bool;
}

/// Resolves a [`CalendarId`] to a concrete [`Calendar`]. The engine consults a
/// provider only when a schedule has overlays; empty-overlay schedules never
/// touch it, so [`NoCalendars`] is a valid provider in that case.
pub trait CalendarProvider {
    /// Whether `date` is in the set for `id`. Returns `None` if this provider
    /// does not supply `id` (the occurrence is then treated as not-in-set).
    fn contains(&self, id: CalendarId, date: NaiveDate) -> Option<bool>;

    /// Whether `date` is in the set for a user-provided calendar name.
    /// Providers that do not support named custom calendars can use the default.
    fn contains_custom(&self, _name: &str, _date: NaiveDate) -> Option<bool> {
        None
    }
}

/// A provider that supplies no calendars. Valid only for schedules with no
/// overlays; using it with overlays makes every calendar test resolve to
/// "not in set".
pub struct NoCalendars;

impl CalendarProvider for NoCalendars {
    fn contains(&self, _id: CalendarId, _date: NaiveDate) -> Option<bool> {
        None
    }
}

/// A closure-backed provider, convenient for tests and ad-hoc calendars.
impl<F> CalendarProvider for F
where
    F: Fn(CalendarId, NaiveDate) -> Option<bool>,
{
    fn contains(&self, id: CalendarId, date: NaiveDate) -> Option<bool> {
        self(id, date)
    }
}

#[cfg(feature = "calendars")]
pub use builtin::DefaultCalendars;

#[cfg(feature = "calendars")]
mod builtin {
    use super::CalendarProvider;
    use crate::holidays::HolidayCalendar;
    use crate::schedule::CalendarId;
    use chrono::NaiveDate;

    /// [`CalendarProvider`] for the built-in US-federal and NYSE holiday
    /// calendars.
    pub struct DefaultCalendars {
        nyse: HolidayCalendar,
        us_federal: HolidayCalendar,
    }

    impl DefaultCalendars {
        pub fn new() -> Self {
            DefaultCalendars {
                nyse: HolidayCalendar::nyse(),
                us_federal: HolidayCalendar::us_federal(),
            }
        }
    }

    impl Default for DefaultCalendars {
        fn default() -> Self {
            Self::new()
        }
    }

    impl CalendarProvider for DefaultCalendars {
        fn contains(&self, id: CalendarId, date: NaiveDate) -> Option<bool> {
            Some(match id {
                CalendarId::UsFederalHoliday => self.us_federal.is_holiday(date),
                CalendarId::UsBusinessDay => self.us_federal.is_business_day(date),
                CalendarId::NyseHoliday => self.nyse.is_holiday(date),
                CalendarId::NyseTradingDay => self.nyse.is_business_day(date),
            })
        }
    }
}
