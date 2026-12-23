/// Statistics for one standard difficulty.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Record {
    pub played: u64,
    pub won: u64,
    pub best_time: Option<u64>,
    pub current_streak: u64,
    pub best_streak: u64,
}

impl Record {
    pub fn win_percentage(&self) -> u64 {
        if self.played == 0 {
            0
        } else {
            (self.won * 100 + self.played / 2) / self.played
        }
    }

    /// Records a win and returns whether it set a new best time.
    pub fn record_win(&mut self, seconds: u64) -> bool {
        self.played += 1;
        self.won += 1;
        self.current_streak += 1;
        self.best_streak = self.best_streak.max(self.current_streak);

        let new_record = self.best_time.is_none_or(|best| seconds < best);
        if new_record {
            self.best_time = Some(seconds);
        }
        new_record
    }

    pub fn record_loss(&mut self) {
        self.played += 1;
        self.current_streak = 0;
    }
}

/// Beginner, intermediate and expert records.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Stats {
    pub records: [Record; 3],
}

impl Stats {
    pub fn get_mut(&mut self, index: usize) -> &mut Record {
        &mut self.records[index.min(2)]
    }

    pub fn reset(&mut self) {
        *self = Stats::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wins_update_streaks_and_best_time() {
        let mut record = Record::default();
        assert_eq!(record.win_percentage(), 0);

        assert!(record.record_win(10));
        assert_eq!(record.played, 1);
        assert_eq!(record.won, 1);
        assert_eq!(record.best_time, Some(10));
        assert_eq!(record.current_streak, 1);
        assert_eq!(record.best_streak, 1);
        assert_eq!(record.win_percentage(), 100);

        record.record_loss();
        assert_eq!(record.played, 2);
        assert_eq!(record.won, 1);
        assert_eq!(record.current_streak, 0);
        assert_eq!(record.best_streak, 1);
        assert_eq!(record.win_percentage(), 50);

        assert!(!record.record_win(12));
        assert_eq!(record.best_time, Some(10));
        assert_eq!(record.current_streak, 1);
        assert!(record.record_win(8));
        assert_eq!(record.best_time, Some(8));
        assert_eq!(record.current_streak, 2);
        assert_eq!(record.best_streak, 2);
        assert_eq!(record.win_percentage(), 75);
    }

    #[test]
    fn percentage_rounds_to_nearest_integer() {
        let mut record = Record::default();
        record.played = 3;
        record.won = 1;
        assert_eq!(record.win_percentage(), 33);

        record.played = 3;
        record.won = 2;
        assert_eq!(record.win_percentage(), 67);
    }
}
