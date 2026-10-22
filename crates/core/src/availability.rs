//! Time arithmetic for blocks on the calendar. Everything here is local time
//! and has no side effects, so it is tested directly.

use chrono::NaiveDateTime;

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

    /// The part both intervals cover, if any.
    pub fn overlap(&self, other: &Interval) -> Option<Interval> {
        Interval::new(self.start.max(other.start), self.end.min(other.end))
    }
}

/// Places overlapping intervals side by side: returns, for each interval in
/// the order given, its lane and how many lanes its cluster of overlapping
/// intervals needs.
pub fn lanes(items: &[Interval]) -> Vec<(usize, usize)> {
    let mut order: Vec<usize> = (0..items.len()).collect();
    order.sort_by_key(|&index| (items[index].start, items[index].end));

    let mut placed = vec![(0, 1); items.len()];
    let mut cluster: Vec<usize> = Vec::new();
    let mut lane_ends: Vec<NaiveDateTime> = Vec::new();
    let mut cluster_end = NaiveDateTime::MIN;

    fn close(cluster: &mut Vec<usize>, lanes: usize, placed: &mut [(usize, usize)]) {
        for index in cluster.drain(..) {
            placed[index].1 = lanes;
        }
    }

    for index in order {
        let item = items[index];
        if item.start >= cluster_end && !cluster.is_empty() {
            close(&mut cluster, lane_ends.len(), &mut placed);
            lane_ends.clear();
        }
        let lane = match lane_ends.iter().position(|end| *end <= item.start) {
            Some(free) => {
                lane_ends[free] = item.end;
                free
            }
            None => {
                lane_ends.push(item.end);
                lane_ends.len() - 1
            }
        };
        placed[index].0 = lane;
        cluster.push(index);
        cluster_end = if cluster.len() == 1 {
            item.end
        } else {
            cluster_end.max(item.end)
        };
    }
    close(&mut cluster, lane_ends.len(), &mut placed);
    placed
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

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
    fn new_rejects_empty_and_backwards() {
        assert!(Interval::new(at(1, 9), at(1, 9)).is_none());
        assert!(Interval::new(at(1, 10), at(1, 9)).is_none());
    }

    #[test]
    fn overlap_is_the_shared_part() {
        assert_eq!(iv(1, 8, 12).overlap(&iv(1, 10, 14)), Some(iv(1, 10, 12)));
        assert_eq!(
            iv(1, 8, 10).overlap(&iv(1, 10, 12)),
            None,
            "touching is not overlapping"
        );
        let night = Interval::new(at(1, 22), at(2, 2)).unwrap();
        assert_eq!(iv(2, 0, 12).overlap(&night), Some(iv(2, 0, 2)));
    }

    #[test]
    fn lanes_keep_separate_blocks_full_width() {
        let placed = lanes(&[iv(1, 9, 10), iv(1, 10, 11), iv(1, 14, 15)]);
        assert_eq!(placed, vec![(0, 1), (0, 1), (0, 1)]);
    }

    #[test]
    fn lanes_split_overlapping_blocks() {
        // 9-11 and 10-12 overlap; 11-12 can reuse the first lane.
        let placed = lanes(&[iv(1, 10, 12), iv(1, 9, 11), iv(1, 11, 12), iv(1, 13, 14)]);
        assert_eq!(placed, vec![(1, 2), (0, 2), (0, 2), (0, 1)]);
    }
}
