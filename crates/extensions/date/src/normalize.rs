//! PHP normalizes overflowing components: `gmmktime(0, 0, 0, 13, 1, 2024)` is 2025.
//! Explicit wrapping also reproduces timelib's signed arithmetic at integer extremes.

use crate::calendar::{Civil, month_days, narrow_days};

pub(crate) fn civil(mut date: Civil) -> Civil {
    carry(&mut date.second, &mut date.minute, 60);
    carry(&mut date.minute, &mut date.hour, 60);
    carry(&mut date.hour, &mut date.day, 24);
    normalize_month(&mut date);
    if date.day >= 146097 || date.day <= -146097 {
        date.year = date.year.wrapping_add(400 * (date.day / 146097));
        date.day %= 146097;
    }
    if date.day <= 0 || date.day > month_days(date.year, date.month) {
        move_days(&mut date);
    }
    date
}

/// A day outside its month (`@1700000000` is second 1700000000 of the first
/// of January 1970): counts the days, whatever their number. The calendar
/// repeats every 400 years, so the count starts at such a year and stays
/// small.
fn move_days(date: &mut Civil) {
    let year_of_era = date.year.rem_euclid(400);
    let first = date.year.wrapping_sub(year_of_era);
    let day = narrow_days(year_of_era, date.month, 1) + date.day - 1;
    let moved = Civil::from_timestamp(day * 86400);
    date.year = first.wrapping_add(moved.year);
    date.month = moved.month;
    date.day = moved.day;
}

pub fn timestamp(date: Civil) -> i64 {
    let date = civil(date);
    let year = date.year.wrapping_sub(i64::from(date.month <= 2));
    let era = if year >= 0 {
        year
    } else {
        year.wrapping_sub(399)
    } / 400;
    let year_of_era = year.wrapping_sub(era.wrapping_mul(400));
    let march_month = date.month + if date.month > 2 { -3 } else { 9 };
    let day_of_year = (153 * march_month + 2) / 5 + date.day - 1;
    let day_of_era = year_of_era
        .wrapping_mul(365)
        .wrapping_add(year_of_era / 4)
        .wrapping_sub(year_of_era / 100)
        .wrapping_add(day_of_year);
    let days = era
        .wrapping_mul(146097)
        .wrapping_add(day_of_era)
        .wrapping_sub(719468);
    days.wrapping_mul(86400)
        .wrapping_add(date.hour * 3600 + date.minute * 60 + date.second)
}

fn carry(value: &mut i64, larger: &mut i64, base: i64) {
    // A component already in range carries nothing: skip the divisions.
    if (0..base).contains(value) {
        return;
    }
    *larger = larger.wrapping_add(value.div_euclid(base));
    *value = value.rem_euclid(base);
}

fn normalize_month(date: &mut Civil) {
    // The usual case; the wide division below costs a library call.
    if (1..=12).contains(&date.month) {
        return;
    }
    let month = i128::from(date.month) - 1;
    date.year = date.year.wrapping_add(month.div_euclid(12) as i64);
    date.month = (month.rem_euclid(12) + 1) as i64;
}

#[cfg(test)]
mod tests {
    use super::{Civil, civil, normalize_month};
    use crate::calendar::month_days;

    /// Goes from month to month, as the definition of the calendar does.
    fn walked(mut date: Civil) -> Civil {
        while date.day <= 0 {
            date.month -= 1;
            normalize_month(&mut date);
            date.day += month_days(date.year, date.month);
        }
        while date.day > month_days(date.year, date.month) {
            date.day -= month_days(date.year, date.month);
            date.month += 1;
            normalize_month(&mut date);
        }
        date
    }

    #[test]
    fn days_outside_a_month_move_as_from_month_to_month() {
        let years = [
            -401,
            -400,
            -1,
            0,
            1,
            1900,
            1970,
            1999,
            2000,
            2024,
            i64::MAX - 800,
            i64::MIN + 800,
        ];
        for year in years {
            for month in 1..=12 {
                for day in (-800..800).chain([-146096, -36525, 19675, 146096]) {
                    let date = Civil {
                        year,
                        month,
                        day,
                        hour: 1,
                        minute: 2,
                        second: 3,
                    };
                    let (found, expected) = (civil(date), walked(date));
                    assert_eq!(
                        (found.year, found.month, found.day, found.hour),
                        (expected.year, expected.month, expected.day, expected.hour),
                        "{date:?}"
                    );
                }
            }
        }
    }
}
