//! Time arithmetic for free and busy blocks. Everything here is local time
//! and has no side effects, so it is tested directly.

use chrono::{Duration, NaiveDate, NaiveDateTime, NaiveTime};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Interval {
    pub start: NaiveDateTime,
    pub end: NaiveDateTime,
}

impl Interval {
    /// `None` when the interval would be empty or backwards.
    pub fn new(start: NaiveDateTime, end: NaiveDateTime) -> Option<Self> {
        (end > start).then_some(Self { start, end })
    }
}

/// Sorts intervals and joins the ones that overlap or touch.
pub fn merge(mut items: Vec<Interval>) -> Vec<Interval> {
    items.retain(|item| item.end > item.start);
    items.sort();
    let mut merged: Vec<Interval> = Vec::with_capacity(items.len());
    for item in items {
        match merged.last_mut() {
            Some(last) if item.start <= last.end => last.end = last.end.max(item.end),
            _ => merged.push(item),
        }
    }
    merged
}

/// The parts of `window` that no busy interval covers, sorted and disjoint.
pub fn free_within(window: Interval, busy: &[Interval]) -> Vec<Interval> {
    let mut free = Vec::new();
    let mut cursor = window.start;
    for block in merge(busy.to_vec()) {
        if block.start >= window.end {
            break;
        }
        if block.end <= cursor {
            continue;
        }
        if block.start > cursor {
            free.push(Interval {
                start: cursor,
                end: block.start,
            });
        }
        cursor = cursor.max(block.end);
    }
    if cursor < window.end {
        free.push(Interval {
            start: cursor,
            end: window.end,
        });
    }
    free
}

/// The overlap of two sorted, disjoint lists.
pub fn intersect(a: &[Interval], b: &[Interval]) -> Vec<Interval> {
    let (mut i, mut j) = (0, 0);
    let mut out = Vec::new();
    while i < a.len() && j < b.len() {
        let start = a[i].start.max(b[j].start);
        let end = a[i].end.min(b[j].end);
        if end > start {
            out.push(Interval { start, end });
        }
        if a[i].end < b[j].end {
            i += 1;
        } else {
            j += 1;
        }
    }
    out
}

/// One window per day, from `day_start` to `day_end`, for `days` days.
pub fn daily_windows(
    first: NaiveDate,
    days: i64,
    day_start: NaiveTime,
    day_end: NaiveTime,
) -> Vec<Interval> {
    (0..days)
        .filter_map(|offset| {
            let day = first + Duration::days(offset);
            Interval::new(day.and_time(day_start), day.and_time(day_end))
        })
        .collect()
}

/// The times inside `windows` when every member is free. Each member's busy
/// blocks are given as one list.
pub fn everyone_free(windows: &[Interval], busy_by_member: &[Vec<Interval>]) -> Vec<Interval> {
    let mut common: Vec<Interval> = Vec::new();
    for window in windows {
        let mut acc = vec![*window];
        for busy in busy_by_member {
            acc = intersect(&acc, &free_within(*window, busy));
            if acc.is_empty() {
                break;
            }
        }
        common.extend(acc);
    }
    common
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(day: u32, hour: u32) -> NaiveDateTime {
        NaiveDate::from_ymd_opt(2026, 10, day)
            .unwrap()
            .and_hms_opt(hour, 0, 0)
            .unwrap()
    }

    fn iv(day: u32, from: u32, to: u32) -> Interval {
        Interval::new(at(day, from), at(day, to)).unwrap()
    }

    #[test]
    fn merge_joins_overlapping_and_touching_blocks() {
        let merged = merge(vec![
            iv(1, 9, 10),
            iv(1, 10, 11),
            iv(1, 10, 12),
            iv(1, 14, 15),
        ]);
        assert_eq!(merged, vec![iv(1, 9, 12), iv(1, 14, 15)]);
    }

    #[test]
    fn free_within_is_the_complement_of_busy() {
        let window = iv(1, 8, 22);
        let free = free_within(window, &[iv(1, 9, 10), iv(1, 12, 13), iv(1, 21, 23)]);
        assert_eq!(free, vec![iv(1, 8, 9), iv(1, 10, 12), iv(1, 13, 21)]);
    }

    #[test]
    fn free_within_ignores_blocks_outside_the_window() {
        let free = free_within(iv(1, 8, 10), &[iv(1, 1, 7), iv(1, 11, 12)]);
        assert_eq!(free, vec![iv(1, 8, 10)]);
    }

    #[test]
    fn back_to_back_blocks_leave_no_gap() {
        let free = free_within(iv(1, 8, 12), &[iv(1, 9, 10), iv(1, 10, 11)]);
        assert_eq!(free, vec![iv(1, 8, 9), iv(1, 11, 12)]);
    }

    #[test]
    fn busy_block_across_midnight_only_hits_the_hours_it_covers() {
        let night = Interval::new(at(1, 22), at(2, 2)).unwrap();
        assert_eq!(free_within(iv(2, 8, 12), &[night]), vec![iv(2, 8, 12)]);
        assert_eq!(free_within(iv(2, 1, 12), &[night]), vec![iv(2, 2, 12)]);
    }

    #[test]
    fn everyone_free_is_the_overlap_of_all_members() {
        let windows = vec![iv(1, 8, 20)];
        let alice = vec![iv(1, 9, 11), iv(1, 14, 16)];
        let bob = vec![iv(1, 10, 12), iv(1, 17, 18)];
        let common = everyone_free(&windows, &[alice, bob]);
        assert_eq!(
            common,
            vec![iv(1, 8, 9), iv(1, 12, 14), iv(1, 16, 17), iv(1, 18, 20)]
        );
    }

    #[test]
    fn everyone_free_is_empty_when_someone_is_busy_all_day() {
        let windows = vec![iv(1, 8, 12)];
        let common = everyone_free(&windows, &[vec![], vec![iv(1, 8, 12)]]);
        assert!(common.is_empty());
    }
}
