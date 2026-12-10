//! Date and time utility functions for week-based calculations.

use jiff::{SignedDuration, ToSpan, ZonedDateTime, civil::Date};

const NUM_DEFAULT_WEEK: i64 = 52 * 2;

/// Day 0 of `WeekId` and of every day number saved in the `.ron`: never change it.
const EPOCH: Date = Date::constant(1970, 1, 1);

/// Date from year, month (1-12) and day. None if it doesn't exist or the year is
/// outside jiff's range (±9999).
pub fn ymd(year: i32, month: u32, day: u32) -> Option<Date> {
    Date::new(
        i16::try_from(year).ok()?,
        i8::try_from(month).ok()?,
        i8::try_from(day).ok()?,
    )
    .ok()
}

/// Converts a date to days since Unix epoch (1970-01-01).
pub fn local_to_days(dt: &Date) -> i32 {
    (dt.duration_since(EPOCH).as_hours() / 24) as i32
}

/// Converts days since Unix epoch to a date; out of jiff's range (years ±9999)
/// it stops at the first / last valid day.
pub fn days_to_local(days: i32) -> Date {
    EPOCH.saturating_add(SignedDuration::from_hours(days as i64 * 24))
}

/// Year of the day `days`.
pub fn year_of(days: i32) -> i32 {
    days_to_local(days).year() as i32
}

/// (year, month 1-12) of the day `days`.
pub fn month_of(days: i32) -> (i32, u32) {
    let d = days_to_local(days);
    (d.year() as i32, d.month() as u32)
}

/// Returns the first day (Monday) of the week containing `data`.
pub fn primo_giorno_settimana_corrente(data: &Date) -> Date {
    let giorni_da_lunedi = data.weekday().to_monday_zero_offset();
    data.saturating_sub(SignedDuration::from_hours(giorni_da_lunedi as i64 * 24))
}

/// Today's date in **local** time: the single source of "today" for the whole
/// app (grid, footer, exports). UTC would still show the previous day — and on
/// Monday the previous week — in the first hours after midnight in Italy.
pub fn today() -> Date {
    ZonedDateTime::now().date()
}

/// Today as days since Unix epoch (same unit as `WeekId`).
pub fn today_days() -> i32 {
    local_to_days(&today())
}

/// Monday of the current week as days since Unix epoch (same unit as `WeekId`).
pub fn current_monday_days() -> i32 {
    local_to_days(&primo_giorno_settimana_corrente(&today()))
}

/// Label of the week containing `days`: its Monday as "yy-mm-dd", the format
/// used by the grid header, the footer and the dialogs (inverse of
/// `parse_date_str`).
pub fn week_label(days: i32) -> String {
    primo_giorno_settimana_corrente(&days_to_local(days))
        .strftime("%y-%m-%d")
        .to_string()
}

/// Parses a date string in "yy-mm-dd" or "yyyy-mm-dd" format and returns the
/// Monday of that week as days since Unix epoch. Returns None on parse failure.
pub fn parse_date_str(s: &str) -> Option<i32> {
    let date = parse_ymd(s)?;
    let monday = primo_giorno_settimana_corrente(&date);
    Some(local_to_days(&monday))
}

/// Parses "yy-mm-dd" or "yyyy-mm-dd" (two-digit years are 20yy) into the exact
/// day, not aligned to Monday. None if empty or not a valid date.
pub fn parse_ymd(s: &str) -> Option<Date> {
    let parts: Vec<&str> = s.trim().split('-').collect();
    if parts.len() != 3 {
        return None;
    }
    let year: i32 = parts[0].parse().ok()?;
    let month: u32 = parts[1].parse().ok()?;
    let day: u32 = parts[2].parse().ok()?;
    let year = if year < 100 { year + 2000 } else { year };
    ymd(year, month, day)
}

/// Default week range: from the current week's Monday (or `start`, if earlier)
/// to `NUM_DEFAULT_WEEK` weeks after today.
/// Returns `(number_of_weeks, start_week_days, end_week_days)`.
pub fn get_default_weeks(start: Option<i32>) -> (i32, i32, i32) {
    let today = today();
    let start_date = local_to_days(&primo_giorno_settimana_corrente(&today));
    let start_date = start.map_or(start_date, |s| start_date.min(s));
    let end_date = local_to_days(&primo_giorno_settimana_corrente(
        &today.saturating_add(NUM_DEFAULT_WEEK.weeks()),
    ));

    ((end_date - start_date) / 7, start_date, end_date)
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::{Weekday, date};

    #[test]
    fn week_label_is_the_monday_and_round_trips_with_parse() {
        // mercoledì 3 gennaio 2024 → lunedì 1° gennaio
        let wed = local_to_days(&date(2024, 1, 3));
        assert_eq!(week_label(wed), "24-01-01");
        assert_eq!(parse_date_str(&week_label(wed)), Some(wed - 2));
    }

    #[test]
    fn today_and_current_monday_agree() {
        let t = today();
        assert_eq!(today_days(), local_to_days(&t));
        let monday = current_monday_days();
        assert_eq!(days_to_local(monday).weekday(), Weekday::Monday);
        assert!(monday <= today_days() && today_days() < monday + 7);
    }

    #[test]
    fn test_local_to_days_and_back() {
        let date = date(2024, 1, 1);
        let days = local_to_days(&date);
        let converted = days_to_local(days);
        assert_eq!(date, converted);
    }

    #[test]
    fn test_primo_giorno_settimana_monday() {
        // Already a Monday
        let monday = date(2024, 1, 1);
        let result = primo_giorno_settimana_corrente(&monday);
        assert_eq!(result, monday);
    }

    #[test]
    fn test_primo_giorno_settimana_wednesday() {
        // Wednesday, should return Monday
        let wednesday = date(2024, 1, 3);
        let monday = date(2024, 1, 1);
        let result = primo_giorno_settimana_corrente(&wednesday);
        assert_eq!(result, monday);
    }

    #[test]
    fn test_primo_giorno_settimana_sunday() {
        // Sunday, should return Monday of that week
        let sunday = date(2024, 1, 7);
        let monday = date(2024, 1, 1);
        let result = primo_giorno_settimana_corrente(&sunday);
        assert_eq!(result, monday);
    }

    /// I numeri di giorno sono salvati nel `.ron`: l'origine non deve cambiare.
    #[test]
    fn day_numbers_keep_their_origin_and_round_trip() {
        for (d, days) in [
            (date(1970, 1, 1), 0),
            (date(1969, 12, 31), -1),
            (date(2000, 2, 29), 11016),
            (date(2026, 1, 5), 20458),
            (date(2026, 12, 10), 20797),
        ] {
            assert_eq!(local_to_days(&d), days, "{d}");
            assert_eq!(days_to_local(days), d);
        }
        for days in -30_000..120_000 {
            assert_eq!(local_to_days(&days_to_local(days)), days);
        }
        // Fuori intervallo: nessun panico, ci si ferma all'ultimo giorno valido.
        assert_eq!(days_to_local(i32::MAX), Date::MAX);
        assert_eq!(days_to_local(i32::MIN), Date::MIN);
    }

    #[test]
    fn parse_ymd_accepts_two_digit_years_and_rejects_bad_dates() {
        let d = date(2026, 10, 24);
        for s in ["26-10-24", " 2026-10-24 ", d.to_string().as_str()] {
            assert_eq!(parse_ymd(s), Some(d), "{s:?}");
        }
        for bad in ["", "26-13-01", "26-02-30", "26-10", "x-1-1", "20000-1-1", "26-300-1"] {
            assert_eq!(parse_ymd(bad), None, "{bad:?}");
        }
    }
}
