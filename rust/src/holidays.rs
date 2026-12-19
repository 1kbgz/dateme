//! Built-in US federal and NYSE holiday calendars, computed from year-based
//! rules with no external data.

use chrono::{Datelike, Duration, NaiveDate, Weekday};

/// A holiday whose date depends only on the calendar year.
enum HolidayRule {
    /// Fixed month/day observed on the nearest weekday (Sat → Fri, Sun → Mon),
    /// starting in `since_year` when set. The observed date is only matched
    /// within the holiday's own year, so a Saturday Jan 1 is not observed on
    /// the preceding Dec 31.
    Fixed {
        month: u32,
        day: u32,
        since_year: Option<i32>,
    },
    /// `n`th `weekday` of `month`; negative `n` counts from the end (-1 = last).
    NthWeekday {
        month: u32,
        weekday: Weekday,
        n: i32,
    },
    /// Easter Sunday plus an offset in days (Good Friday = -2).
    EasterOffset(i64),
    /// Explicit one-off `(year, month, day)` dates.
    Tabulated(&'static [(i32, u32, u32)]),
}

impl HolidayRule {
    fn matches(&self, date: NaiveDate) -> bool {
        let year = date.year();
        let observed = match *self {
            HolidayRule::Fixed {
                month,
                day,
                since_year,
            } => {
                if since_year.is_some_and(|s| year < s) {
                    return false;
                }
                NaiveDate::from_ymd_opt(year, month, day).map(nearest_weekday)
            }
            HolidayRule::NthWeekday { month, weekday, n } => {
                nth_weekday_of_month(year, month, weekday, n)
            }
            HolidayRule::EasterOffset(offset) => {
                easter_sunday(year).map(|e| e + Duration::days(offset))
            }
            HolidayRule::Tabulated(table) => {
                return table
                    .iter()
                    .any(|&(y, m, d)| (y, m, d) == (year, date.month(), date.day()));
            }
        };
        observed == Some(date)
    }
}

fn nearest_weekday(d: NaiveDate) -> NaiveDate {
    match d.weekday() {
        Weekday::Sat => d - Duration::days(1),
        Weekday::Sun => d + Duration::days(1),
        _ => d,
    }
}

/// `n`th occurrence of `weekday` in `month`/`year`; negative `n` counts from
/// the end of the month (-1 = last).
fn nth_weekday_of_month(year: i32, month: u32, weekday: Weekday, n: i32) -> Option<NaiveDate> {
    if n == 0 {
        return None;
    }
    let candidate = if n > 0 {
        let first = NaiveDate::from_ymd_opt(year, month, 1)?;
        let offset = (weekday.num_days_from_monday() as i64
            - first.weekday().num_days_from_monday() as i64)
            .rem_euclid(7)
            + 7 * (n as i64 - 1);
        first + Duration::days(offset)
    } else {
        let next_month = if month == 12 {
            NaiveDate::from_ymd_opt(year + 1, 1, 1)?
        } else {
            NaiveDate::from_ymd_opt(year, month + 1, 1)?
        };
        let last = next_month - Duration::days(1);
        let back = (last.weekday().num_days_from_monday() as i64
            - weekday.num_days_from_monday() as i64)
            .rem_euclid(7);
        last - Duration::days(back + 7 * (-n as i64 - 1))
    };
    (candidate.month() == month).then_some(candidate)
}

/// Easter Sunday via the anonymous Gregorian (Meeus/Jones/Butcher) algorithm.
fn easter_sunday(year: i32) -> Option<NaiveDate> {
    let a = year % 19;
    let b = year / 100;
    let c = year % 100;
    let d = b / 4;
    let e = b % 4;
    let f = (b + 8) / 25;
    let g = (b - f + 1) / 3;
    let h = (19 * a + b - d - g + 15) % 30;
    let i = c / 4;
    let k = c % 4;
    let l = (32 + 2 * e + 2 * i - h - k) % 7;
    let m = (a + 11 * h + 22 * l) / 451;
    let month = (h + l - 7 * m + 114) / 31;
    let day = ((h + l - 7 * m + 114) % 31) + 1;
    NaiveDate::from_ymd_opt(year, month as u32, day as u32)
}

/// A Monday-Friday business week with a set of holiday rules.
pub(crate) struct HolidayCalendar {
    rules: Vec<HolidayRule>,
}

impl HolidayCalendar {
    pub(crate) fn is_holiday(&self, date: NaiveDate) -> bool {
        self.rules.iter().any(|rule| rule.matches(date))
    }

    pub(crate) fn is_business_day(&self, date: NaiveDate) -> bool {
        !matches!(date.weekday(), Weekday::Sat | Weekday::Sun) && !self.is_holiday(date)
    }

    /// The 11 US federal holidays (observed).
    pub(crate) fn us_federal() -> Self {
        HolidayCalendar {
            rules: vec![
                fixed(1, 1, None),        // New Year's Day
                nth(1, Weekday::Mon, 3),  // Martin Luther King Jr. Day
                nth(2, Weekday::Mon, 3),  // Washington's Birthday
                nth(5, Weekday::Mon, -1), // Memorial Day
                fixed(6, 19, Some(2021)), // Juneteenth
                fixed(7, 4, None),        // Independence Day
                nth(9, Weekday::Mon, 1),  // Labor Day
                nth(10, Weekday::Mon, 2), // Columbus Day
                fixed(11, 11, None),      // Veterans Day
                nth(11, Weekday::Thu, 4), // Thanksgiving
                fixed(12, 25, None),      // Christmas Day
            ],
        }
    }

    /// NYSE full-day market closures.
    pub(crate) fn nyse() -> Self {
        HolidayCalendar {
            rules: vec![
                fixed(1, 1, None),             // New Year's Day
                nth(1, Weekday::Mon, 3),       // Martin Luther King Jr. Day
                nth(2, Weekday::Mon, 3),       // Washington's Birthday
                HolidayRule::EasterOffset(-2), // Good Friday
                nth(5, Weekday::Mon, -1),      // Memorial Day
                fixed(6, 19, Some(2022)),      // Juneteenth
                fixed(7, 4, None),             // Independence Day
                nth(9, Weekday::Mon, 1),       // Labor Day
                nth(11, Weekday::Thu, 4),      // Thanksgiving
                fixed(12, 25, None),           // Christmas Day
                HolidayRule::Tabulated(US_SPECIAL_CLOSURES),
            ],
        }
    }
}

/// Unscheduled full-day US equity market closures.
static US_SPECIAL_CLOSURES: &[(i32, u32, u32)] = &[
    (2001, 9, 11), // September 11 attacks
    (2001, 9, 12),
    (2001, 9, 13),
    (2001, 9, 14),
    (2004, 6, 11),  // President Reagan, day of mourning
    (2007, 1, 2),   // President Ford, day of mourning
    (2012, 10, 29), // Hurricane Sandy
    (2012, 10, 30),
    (2018, 12, 5), // President G.H.W. Bush, day of mourning
    (2025, 1, 9),  // President Carter, day of mourning
];

fn fixed(month: u32, day: u32, since_year: Option<i32>) -> HolidayRule {
    HolidayRule::Fixed {
        month,
        day,
        since_year,
    }
}

fn nth(month: u32, weekday: Weekday, n: i32) -> HolidayRule {
    HolidayRule::NthWeekday { month, weekday, n }
}
