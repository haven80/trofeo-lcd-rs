//! What the calendar needs from the configuration: which holidays to mark and on which day the
//! week begins. Shared by the calendar element of the free layouts and the calendar tile.

use trofeo_lcd::calendar;

use super::*;

pub struct Days {
    pub list: Vec<chrono::NaiveDate>,
    pub extra: Vec<(u32, u32)>,
    pub sunday_first: bool,
}

/// The holidays of `year` as the settings say (`calendar_country`, `calendar_week_start`,
/// `calendar_extra`).
pub fn days_for(year: i32) -> Days {
    let o = opts();
    let weather_country = crate::weather::country();
    let lang = format!("{:?}", i18n::language()).to_ascii_lowercase();
    let country = calendar::resolve_country(&o.calendar_country, weather_country.as_deref(), &lang);
    let sunday_first = match o.calendar_week_start.as_str() {
        "sunday" => true,
        "monday" => false,
        _ => country.is_some_and(calendar::sunday_first),
    };
    Days { list: country.map(|c| calendar::holidays(c, year)).unwrap_or_default(), extra: calendar::parse_extra(&o.calendar_extra), sunday_first }
}
