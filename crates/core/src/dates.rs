//! Dates as people say them: "Today", "Tomorrow", "In 3 days".

use chrono::NaiveDate;

/// How far `day` is from `today`, in words.
pub fn relative_day(day: NaiveDate, today: NaiveDate) -> String {
    match (day - today).num_days() {
        0 => "Today".into(),
        1 => "Tomorrow".into(),
        -1 => "Yesterday".into(),
        days @ 2..=13 => format!("In {days} days"),
        days @ -13..=-2 => format!("{} days ago", -days),
        days if days > 0 => format!("In {} weeks", days / 7),
        days => format!("{} weeks ago", -days / 7),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_days_then_weeks() {
        let today = NaiveDate::from_ymd_opt(2026, 10, 22).unwrap();
        let day = |offset: i64| today + chrono::Duration::days(offset);
        assert_eq!(relative_day(day(0), today), "Today");
        assert_eq!(relative_day(day(1), today), "Tomorrow");
        assert_eq!(relative_day(day(-1), today), "Yesterday");
        assert_eq!(relative_day(day(5), today), "In 5 days");
        assert_eq!(relative_day(day(-4), today), "4 days ago");
        assert_eq!(relative_day(day(14), today), "In 2 weeks");
        assert_eq!(relative_day(day(-21), today), "3 weeks ago");
    }
}
