//! Run both versions using the commands in README.md.
#![forbid(unsafe_code)]

pub fn invite(occupied: u32, capacity: u32) -> bool {
    if cfg!(proposed) {
        occupied <= capacity
    } else {
        occupied < capacity
    }
}

pub fn completed(events: &[u64]) -> usize {
    if cfg!(proposed) {
        events.len()
    } else {
        events
            .iter()
            .copied()
            .collect::<std::collections::BTreeSet<_>>()
            .len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invite_either_side() {
        assert!(invite(4, 5));
        assert!(!invite(6, 5));
    }
    #[test]
    fn full_team_has_no_seat() {
        assert!(!invite(5, 5));
        assert!(!invite(0, 0));
        assert!(!invite(u32::MAX, u32::MAX));
    }
    #[test]
    fn distinct_deliveries() {
        assert_eq!(completed(&[]), 0);
        assert_eq!(completed(&[10, 11]), 2);
    }
    #[test]
    fn replay_does_not_add_a_task() {
        assert_eq!(completed(&[10, 11, 10]), 2);
        assert_eq!(completed(&[11, 11, 10, 11]), 2);
    }
}
