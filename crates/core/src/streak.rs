use std::collections::BTreeSet;

/// Civil calendar day identifiers (consecutive integers), not elapsed 24h windows.
/// Only completed sessions count. Future dates are ignored; duplicates count once.
/// If there is no session today, yesterday's streak remains current until today ends.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Streak {
    pub current: usize,
    pub best: usize,
}

impl Streak {
    pub fn from_days(today: i64, completed_days: &[i64]) -> Self {
        let days: BTreeSet<i64> = completed_days
            .iter()
            .copied()
            .filter(|day| *day <= today)
            .collect();
        let mut best = 0;
        let mut run = 0;
        let mut previous: Option<i64> = None;
        for day in days {
            run = if previous.and_then(|value| value.checked_add(1)) == Some(day) {
                run + 1
            } else {
                1
            };
            best = best.max(run);
            previous = Some(day);
        }
        let current = if previous.is_some()
            && (previous == Some(today) || previous == today.checked_sub(1))
        {
            run
        } else {
            0
        };
        Self { current, best }
    }
}

#[cfg(test)]
mod tests {
    use super::Streak;

    #[test]
    fn empty_history() {
        assert_eq!(Streak::from_days(100, &[]), Streak::default());
    }

    #[test]
    fn duplicate_and_future_days_do_not_count() {
        assert_eq!(
            Streak::from_days(100, &[100, 98, 99, 99, 101]),
            Streak {
                current: 3,
                best: 3
            }
        );
    }

    #[test]
    fn yesterday_is_still_current() {
        assert_eq!(
            Streak::from_days(100, &[98, 99]),
            Streak {
                current: 2,
                best: 2
            }
        );
    }

    #[test]
    fn gaps_do_not_erase_personal_best() {
        assert_eq!(
            Streak::from_days(100, &[92, 93, 94, 97]),
            Streak {
                current: 0,
                best: 3
            }
        );
    }
}
