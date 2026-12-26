{{ header }}

//! What the bridges share to read a date.

use super::Unfit;
use chrono::Datelike;

/// A date of the source API's answer as a date of the protos, which hold the
/// years 1 to 9999.
pub fn date(d: chrono::NaiveDate) -> Result<{{ date }}, Unfit> {
    let date = {{ date }} { year: d.year(), month: d.month() as i32, day: d.day() as i32 };
    Some(date).filter(|d| (1..=9999).contains(&d.year)).ok_or(Unfit)
}
