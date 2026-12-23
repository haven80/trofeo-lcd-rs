//! The month calendar: which day falls on which weekday, and the public holidays of a country.
//!
//! Everything is worked out from the date, with no network and no files, and the screen that
//! shows it only draws again when the day changes. The holidays are the main national ones
//! (fixed dates, the ones tied to Easter and the "n-th Monday of the month" kind); `calendar_extra`
//! in the configuration adds your own days. Check the official calendar of your country for the
//! regional ones.

use chrono::{Datelike, Duration, NaiveDate, Weekday};

/// The countries with holidays built in: `(code, name)`. `none` = no holidays at all.
pub const COUNTRIES: &[(&str, &str)] = &[
    ("IT", "Italy"),
    ("US", "United States"),
    ("GB", "United Kingdom"),
    ("DE", "Germany"),
    ("FR", "France"),
    ("ES", "Spain"),
    ("PT", "Portugal"),
    ("UA", "Ukraine"),
    ("RU", "Russia"),
    ("none", "No holidays"),
];

/// Easter Sunday (Western churches), by the Gregorian rule.
pub fn easter(year: i32) -> NaiveDate {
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
    let day = (h + l - 7 * m + 114) % 31 + 1;
    NaiveDate::from_ymd_opt(year, month as u32, day as u32).unwrap_or_default()
}

/// Easter Sunday of the Orthodox churches (the Julian rule, 13 days later on our calendar; right
/// for the years 1900-2099).
pub fn orthodox_easter(year: i32) -> NaiveDate {
    let a = year % 4;
    let b = year % 7;
    let c = year % 19;
    let d = (19 * c + 15) % 30;
    let e = (2 * a + 4 * b - d + 34) % 7;
    let month = (d + e + 114) / 31;
    let day = (d + e + 114) % 31 + 1;
    NaiveDate::from_ymd_opt(year, month as u32, day as u32).unwrap_or_default() + Duration::days(13)
}

fn ymd(year: i32, month: u32, day: u32) -> Option<NaiveDate> {
    NaiveDate::from_ymd_opt(year, month, day)
}

/// The `n`-th (1-5) `weekday` of a month.
fn nth_weekday(year: i32, month: u32, weekday: Weekday, n: u32) -> Option<NaiveDate> {
    NaiveDate::from_weekday_of_month_opt(year, month, weekday, n as u8)
}

/// The last `weekday` of a month.
fn last_weekday(year: i32, month: u32, weekday: Weekday) -> Option<NaiveDate> {
    let next = if month == 12 { ymd(year + 1, 1, 1)? } else { ymd(year, month + 1, 1)? };
    let mut d = next - Duration::days(1);
    while d.weekday() != weekday {
        d -= Duration::days(1);
    }
    Some(d)
}

/// The public holidays of `country` (a code of [`COUNTRIES`], any case) in `year`.
pub fn holidays(country: &str, year: i32) -> Vec<NaiveDate> {
    let e = easter(year);
    let fixed = |list: &[(u32, u32)]| -> Vec<NaiveDate> { list.iter().filter_map(|(m, d)| ymd(year, *m, *d)).collect() };
    let mut v = match country.trim().to_ascii_uppercase().as_str() {
        "IT" => {
            let mut v = fixed(&[(1, 1), (1, 6), (4, 25), (5, 1), (6, 2), (8, 15), (11, 1), (12, 8), (12, 25), (12, 26)]);
            v.extend([e, e + Duration::days(1)]);
            v
        }
        "US" => {
            let mut v = fixed(&[(1, 1), (6, 19), (7, 4), (11, 11), (12, 25)]);
            v.extend([
                nth_weekday(year, 1, Weekday::Mon, 3),
                nth_weekday(year, 2, Weekday::Mon, 3),
                last_weekday(year, 5, Weekday::Mon),
                nth_weekday(year, 9, Weekday::Mon, 1),
                nth_weekday(year, 10, Weekday::Mon, 2),
                nth_weekday(year, 11, Weekday::Thu, 4),
            ]
            .into_iter()
            .flatten());
            v
        }
        "GB" => {
            let mut v = fixed(&[(1, 1), (12, 25), (12, 26)]);
            v.extend([e - Duration::days(2), e + Duration::days(1)]);
            v.extend([nth_weekday(year, 5, Weekday::Mon, 1), last_weekday(year, 5, Weekday::Mon), last_weekday(year, 8, Weekday::Mon)].into_iter().flatten());
            v
        }
        "DE" => {
            let mut v = fixed(&[(1, 1), (5, 1), (10, 3), (12, 25), (12, 26)]);
            v.extend([e - Duration::days(2), e + Duration::days(1), e + Duration::days(39), e + Duration::days(50)]);
            v
        }
        "FR" => {
            let mut v = fixed(&[(1, 1), (5, 1), (5, 8), (7, 14), (8, 15), (11, 1), (11, 11), (12, 25)]);
            v.extend([e + Duration::days(1), e + Duration::days(39), e + Duration::days(50)]);
            v
        }
        "ES" => {
            let mut v = fixed(&[(1, 1), (1, 6), (5, 1), (8, 15), (10, 12), (11, 1), (12, 6), (12, 8), (12, 25)]);
            v.push(e - Duration::days(2));
            v
        }
        "PT" => {
            let mut v = fixed(&[(1, 1), (4, 25), (5, 1), (6, 10), (8, 15), (10, 5), (11, 1), (12, 1), (12, 8), (12, 25)]);
            v.extend([e - Duration::days(2), e, e + Duration::days(60)]);
            v
        }
        "UA" => {
            let mut v = fixed(&[(1, 1), (3, 8), (6, 28), (8, 24), (12, 25)]);
            v.push(orthodox_easter(year));
            v
        }
        "RU" => {
            // New Year holidays through 8 January, Defender of the Fatherland Day,
            // International Women's Day, the May holidays, Russia Day and Unity Day.
            let mut v = fixed(&[(1, 1), (1, 2), (1, 3), (1, 4), (1, 5), (1, 6), (1, 7), (1, 8), (2, 23), (3, 8), (5, 1), (5, 9), (6, 12), (11, 4)]);
            v
        }
        _ => Vec::new(),
    };
    v.sort();
    v.dedup();
    v
}

/// Own days from `calendar_extra`: `"12-24, 08-15"` (month-day, every year). A part that is not
/// a day is skipped.
pub fn parse_extra(text: &str) -> Vec<(u32, u32)> {
    text.split(|c| c == ',' || c == ';')
        .filter_map(|part| {
            let (m, d) = part.trim().split_once('-')?;
            let (m, d): (u32, u32) = (m.trim().parse().ok()?, d.trim().parse().ok()?);
            // any leap year will do for checking that the day exists
            ymd(2024, m, d).map(|_| (m, d))
        })
        .collect()
}

/// Does this country's week begin on Sunday?
pub fn sunday_first(country: &str) -> bool {
    matches!(country.trim().to_ascii_uppercase().as_str(), "US")
}

/// One month, as it is drawn: the weeks, each with seven days (`None` outside the month).
pub struct Month {
    pub year: i32,
    pub month: u32,
    pub weeks: Vec<[Option<u32>; 7]>,
}

/// The month `month` of `year`, the week beginning on Monday or on Sunday.
pub fn month_grid(year: i32, month: u32, sunday_first: bool) -> Month {
    let first = ymd(year, month, 1).unwrap_or_default();
    let offset = if sunday_first { first.weekday().num_days_from_sunday() } else { first.weekday().num_days_from_monday() } as usize;
    let days = {
        let next = if month == 12 { ymd(year + 1, 1, 1) } else { ymd(year, month + 1, 1) };
        next.map_or(30, |n| (n - first).num_days() as u32)
    };
    let mut weeks = Vec::new();
    let mut day = 1u32;
    let mut slot = offset;
    while day <= days {
        let mut week = [None; 7];
        while slot < 7 && day <= days {
            week[slot] = Some(day);
            slot += 1;
            day += 1;
        }
        weeks.push(week);
        slot = 0;
    }
    Month { year, month, weeks }
}

/// The weekdays of the header row, from the first day of the week.
pub fn week_header(sunday_first: bool) -> [Weekday; 7] {
    use Weekday::*;
    if sunday_first { [Sun, Mon, Tue, Wed, Thu, Fri, Sat] } else { [Mon, Tue, Wed, Thu, Fri, Sat, Sun] }
}

/// The country that `calendar_country` means: a code, `none`, or `auto` (the country of the
/// weather location when it is known and has holidays here, otherwise the one that goes with
/// the language of the screen). `None` = no holidays.
pub fn resolve_country(setting: &str, weather_country: Option<&str>, language: &str) -> Option<&'static str> {
    let find = |code: &str| COUNTRIES.iter().map(|c| c.0).find(|c| *c != "none" && c.eq_ignore_ascii_case(code.trim()));
    match setting.trim().to_ascii_lowercase().as_str() {
        "none" | "off" | "no" => None,
        "auto" | "" => weather_country.and_then(find).or_else(|| match language.trim().to_ascii_lowercase().as_str() {
            "it" => Some("IT"),
            "de" => Some("DE"),
            "es" => Some("ES"),
            "fr" => Some("FR"),
            "pt" => Some("PT"),
            "ua" | "uk" => Some("UA"),
            "ru" | "rus" => Some("RU"),
            _ => None,
        }),
        other => find(other),
    }
}

/// Is `date` a holiday of `country` or one of the `extra` days?
pub fn is_holiday(list: &[NaiveDate], extra: &[(u32, u32)], date: NaiveDate) -> bool {
    list.contains(&date) || extra.contains(&(date.month(), date.day()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    #[test]
    fn easter_is_right_for_known_years() {
        assert_eq!(easter(2024), d(2024, 3, 31));
        assert_eq!(easter(2025), d(2025, 4, 20));
        assert_eq!(easter(2026), d(2026, 4, 5));
        assert_eq!(easter(2027), d(2027, 3, 28));
        assert_eq!(orthodox_easter(2024), d(2024, 5, 5));
        assert_eq!(orthodox_easter(2025), d(2025, 4, 20));
        assert_eq!(orthodox_easter(2026), d(2026, 4, 12));
    }

    #[test]
    fn the_holidays_of_a_country_come_out_right() {
        let it = holidays("it", 2026);
        assert!(it.contains(&d(2026, 4, 6)), "Easter Monday");
        assert!(it.contains(&d(2026, 6, 2)));
        assert!(!it.contains(&d(2026, 7, 4)));
        let us = holidays("US", 2026);
        assert!(us.contains(&d(2026, 11, 26)), "Thanksgiving");
        assert!(us.contains(&d(2026, 5, 25)), "Memorial Day");
        assert!(us.contains(&d(2026, 1, 19)), "MLK day");
        let de = holidays("DE", 2026);
        assert!(de.contains(&d(2026, 4, 3)), "Good Friday");
        assert!(de.contains(&d(2026, 5, 14)), "Ascension");
        assert!(holidays("none", 2026).is_empty());
        assert!(holidays("XX", 2026).is_empty());
        for (code, _) in COUNTRIES {
            let h = holidays(code, 2026);
            assert!(h.windows(2).all(|w| w[0] < w[1]), "{code} sorted and without repeats");
            assert!(h.iter().all(|x| x.year() == 2026));
        }
    }

    #[test]
    fn a_month_is_laid_out_on_the_right_weekdays() {
        // October 2026 begins on a Thursday and has 31 days
        let m = month_grid(2026, 10, false);
        assert_eq!(m.weeks[0], [None, None, None, Some(1), Some(2), Some(3), Some(4)]);
        assert_eq!(m.weeks.last().unwrap().iter().flatten().last(), Some(&31));
        assert_eq!(m.weeks.iter().flatten().flatten().count(), 31);
        let us = month_grid(2026, 10, true);
        assert_eq!(us.weeks[0], [None, None, None, None, Some(1), Some(2), Some(3)]);
        // February 2027 begins on a Monday: exactly four full weeks
        let f = month_grid(2027, 2, false);
        assert_eq!(f.weeks.len(), 4);
        assert_eq!(f.weeks[0][0], Some(1));
        // February 2028 has 29 days; December works across the year
        assert_eq!(month_grid(2028, 2, false).weeks.iter().flatten().flatten().count(), 29);
        assert_eq!(month_grid(2026, 12, false).weeks.iter().flatten().flatten().count(), 31);
        assert!(month_grid(2026, 8, false).weeks.len() <= 6);
    }

    #[test]
    fn the_country_follows_the_setting_the_weather_or_the_language() {
        assert_eq!(resolve_country("IT", None, "en"), Some("IT"));
        assert_eq!(resolve_country("de", Some("IT"), "en"), Some("DE"));
        assert_eq!(resolve_country("none", Some("IT"), "it"), None);
        assert_eq!(resolve_country("auto", Some("fr"), "it"), Some("FR"));
        assert_eq!(resolve_country("auto", Some("JP"), "it"), Some("IT"));
        assert_eq!(resolve_country("auto", None, "ua"), Some("UA"));
    assert_eq!(resolve_country("auto", None, "ru"), Some("RU"));
    assert_eq!(resolve_country("RU", None, "en"), Some("RU"));
        assert_eq!(resolve_country("auto", None, "en"), None);
        assert_eq!(resolve_country("XX", None, "it"), None);
    }

    #[test]
    fn own_days_are_read_and_wrong_ones_skipped() {
        assert_eq!(parse_extra("12-24, 08-15;2-29"), vec![(12, 24), (8, 15), (2, 29)]);
        assert_eq!(parse_extra("13-01, abc, 02-30, ,"), Vec::<(u32, u32)>::new());
        assert!(is_holiday(&[], &[(12, 24)], d(2031, 12, 24)));
    }

    #[test]
    fn the_week_begins_where_the_country_says() {
        assert!(sunday_first("us"));
        assert!(!sunday_first("IT"));
        assert_eq!(week_header(true)[0], Weekday::Sun);
        assert_eq!(week_header(false)[6], Weekday::Sun);
    }
}
