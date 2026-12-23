use std::collections::VecDeque;

use crate::rng::Rng;

/// Board dimensions and mine count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Config {
    pub width: usize,
    pub height: usize,
    pub mines: usize,
}

pub const BEGINNER: Config = Config {
    width: 9,
    height: 9,
    mines: 10,
};
pub const INTERMEDIATE: Config = Config {
    width: 16,
    height: 16,
    mines: 40,
};
pub const EXPERT: Config = Config {
    width: 30,
    height: 16,
    mines: 99,
};

pub const MIN_WIDTH: usize = 9;
pub const MAX_WIDTH: usize = 30;
pub const MIN_HEIGHT: usize = 9;
pub const MAX_HEIGHT: usize = 24;
pub const MIN_MINES: usize = 10;

/// The maximum mine count for a board. Nine free cells are always kept so the
/// first click can be guaranteed to open an area.
pub fn max_mines(width: usize, height: usize) -> usize {
    width
        .saturating_mul(height)
        .saturating_sub(9)
        .max(MIN_MINES)
}

pub fn sanitize_custom(config: Config) -> Config {
    let width = config.width.clamp(MIN_WIDTH, MAX_WIDTH);
    let height = config.height.clamp(MIN_HEIGHT, MAX_HEIGHT);
    let mines = config.mines.clamp(MIN_MINES, max_mines(width, height));

    Config {
        width,
        height,
        mines,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Difficulty {
    Beginner,
    Intermediate,
    Expert,
    Custom,
}

impl Difficulty {
    pub fn config(self, custom: Config) -> Config {
        match self {
            Difficulty::Beginner => BEGINNER,
            Difficulty::Intermediate => INTERMEDIATE,
            Difficulty::Expert => EXPERT,
            Difficulty::Custom => sanitize_custom(custom),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Difficulty::Beginner => "初级",
            Difficulty::Intermediate => "中级",
            Difficulty::Expert => "高级",
            Difficulty::Custom => "自定义",
        }
    }

    /// Index into the statistics table, or `None` for custom games.
    pub fn preset_index(self) -> Option<usize> {
        match self {
            Difficulty::Beginner => Some(0),
            Difficulty::Intermediate => Some(1),
            Difficulty::Expert => Some(2),
            Difficulty::Custom => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mark {
    #[default]
    None,
    Flag,
    Question,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Cell {
    pub mine: bool,
    pub adjacent: u8,
    pub revealed: bool,
    pub mark: Mark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// No square has been revealed yet; mines are placed on the first reveal.
    Ready,
    Playing,
    Won,
    Lost,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RevealStep {
    pub index: usize,
    /// Distance from the square that started the cascade; used for animation.
    pub depth: u16,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RevealOutcome {
    Ignored,
    Revealed(Vec<RevealStep>),
    Won(Vec<RevealStep>),
    Lost { exploded: usize },
}

pub struct Board {
    width: usize,
    height: usize,
    mines: usize,
    cells: Vec<Cell>,
    placed: bool,
    status: Status,
    exploded: Option<usize>,
    revision: u64,
}

impl Board {
    pub fn new(config: Config) -> Self {
        let cells = config.width * config.height;
        let mines = config.mines.min(cells.saturating_sub(1));

        Self {
            width: config.width,
            height: config.height,
            mines,
            cells: vec![Cell::default(); cells],
            placed: false,
            status: Status::Ready,
            exploded: None,
            revision: 0,
        }
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn cells(&self) -> &[Cell] {
        &self.cells
    }

    pub fn cell(&self, index: usize) -> Cell {
        self.cells[index]
    }

    pub fn status(&self) -> Status {
        self.status
    }

    pub fn exploded(&self) -> Option<usize> {
        self.exploded
    }

    /// Bumped whenever anything visible on the board changes.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn flags(&self) -> usize {
        self.cells
            .iter()
            .filter(|cell| cell.mark == Mark::Flag)
            .count()
    }

    pub fn remaining_mines(&self) -> i32 {
        self.mines as i32 - self.flags() as i32
    }

    fn touch(&mut self) {
        self.revision = self.revision.wrapping_add(1);
    }

    fn for_each_neighbor(&self, index: usize, mut f: impl FnMut(usize)) {
        if self.width == 0 || self.height == 0 {
            return;
        }

        let x = index % self.width;
        let y = index / self.width;
        let x0 = x.saturating_sub(1);
        let y0 = y.saturating_sub(1);
        let x1 = (x + 1).min(self.width - 1);
        let y1 = (y + 1).min(self.height - 1);

        for ny in y0..=y1 {
            for nx in x0..=x1 {
                if nx != x || ny != y {
                    f(ny * self.width + nx);
                }
            }
        }
    }

    fn count_adjacent_mines(&self, index: usize) -> u8 {
        let mut count = 0;
        self.for_each_neighbor(index, |neighbor| {
            if self.cells[neighbor].mine {
                count += 1;
            }
        });
        count
    }

    fn place_mines(&mut self, first: usize, rng: &mut Rng) {
        let total = self.cells.len();

        let mut protected = Vec::with_capacity(9);
        protected.push(first);
        self.for_each_neighbor(first, |neighbor| protected.push(neighbor));

        // Usually the whole 3x3 around the first click is kept clear, which
        // guarantees a safe opening. Very dense custom boards keep only the
        // clicked square itself clear.
        let protect_area = self.mines <= total.saturating_sub(protected.len());

        let mut candidates = Vec::with_capacity(total);
        for index in 0..total {
            let is_protected = if protect_area {
                protected.contains(&index)
            } else {
                index == first
            };
            if !is_protected {
                candidates.push(index);
            }
        }

        let count = self.mines.min(candidates.len());
        for i in 0..count {
            let j = i + rng.below(candidates.len() - i);
            candidates.swap(i, j);
            self.cells[candidates[i]].mine = true;
        }

        for index in 0..total {
            self.cells[index].adjacent = if self.cells[index].mine {
                0
            } else {
                self.count_adjacent_mines(index)
            };
        }
    }

    /// Left-click on a square.
    pub fn reveal(&mut self, index: usize, rng: &mut Rng) -> RevealOutcome {
        let outcome = self.reveal_inner(index, rng);
        if outcome != RevealOutcome::Ignored {
            self.touch();
        }
        outcome
    }

    fn reveal_inner(&mut self, index: usize, rng: &mut Rng) -> RevealOutcome {
        if index >= self.cells.len() || matches!(self.status, Status::Won | Status::Lost) {
            return RevealOutcome::Ignored;
        }

        let cell = self.cells[index];
        if cell.revealed || cell.mark == Mark::Flag {
            return RevealOutcome::Ignored;
        }

        if !self.placed {
            self.place_mines(index, rng);
            self.placed = true;
            self.status = Status::Playing;
        }

        if self.cells[index].mine {
            self.status = Status::Lost;
            self.exploded = Some(index);
            return RevealOutcome::Lost { exploded: index };
        }

        let steps = self.reveal_flood(index);
        if self.all_safe_revealed() {
            self.finish_win();
            RevealOutcome::Won(steps)
        } else {
            RevealOutcome::Revealed(steps)
        }
    }

    /// Reveals `start` and, if it has no adjacent mines, floods its neighbours.
    fn reveal_flood(&mut self, start: usize) -> Vec<RevealStep> {
        let mut steps = Vec::new();
        let mut queue = VecDeque::new();

        self.cells[start].revealed = true;
        self.cells[start].mark = Mark::None;
        steps.push(RevealStep {
            index: start,
            depth: 0,
        });
        if self.cells[start].adjacent == 0 {
            queue.push_back((start, 1u16));
        }

        while let Some((index, depth)) = queue.pop_front() {
            let width = self.width;
            let height = self.height;
            let x = index % width;
            let y = index / width;
            let x0 = x.saturating_sub(1);
            let y0 = y.saturating_sub(1);
            let x1 = (x + 1).min(width - 1);
            let y1 = (y + 1).min(height - 1);

            for ny in y0..=y1 {
                for nx in x0..=x1 {
                    if nx == x && ny == y {
                        continue;
                    }
                    let neighbor = ny * width + nx;
                    let cell = &mut self.cells[neighbor];
                    if cell.revealed || cell.mark == Mark::Flag {
                        continue;
                    }
                    cell.revealed = true;
                    cell.mark = Mark::None;
                    steps.push(RevealStep {
                        index: neighbor,
                        depth,
                    });
                    if cell.adjacent == 0 {
                        queue.push_back((neighbor, depth.saturating_add(1)));
                    }
                }
            }
        }

        steps
    }

    fn all_safe_revealed(&self) -> bool {
        self.cells.iter().all(|cell| cell.mine || cell.revealed)
    }

    fn finish_win(&mut self) {
        self.status = Status::Won;
        for cell in &mut self.cells {
            if cell.mine {
                cell.mark = Mark::Flag;
            }
        }
    }

    /// Right-click on a square. Returns whether anything changed.
    pub fn toggle_mark(&mut self, index: usize, allow_question: bool) -> bool {
        if index >= self.cells.len() || matches!(self.status, Status::Won | Status::Lost) {
            return false;
        }

        let cell = &mut self.cells[index];
        if cell.revealed {
            return false;
        }

        cell.mark = match cell.mark {
            Mark::None => Mark::Flag,
            Mark::Flag => {
                if allow_question {
                    Mark::Question
                } else {
                    Mark::None
                }
            }
            Mark::Question => Mark::None,
        };

        self.touch();
        true
    }

    /// Middle-click, or left+right click, on a revealed number.
    pub fn chord(&mut self, index: usize) -> RevealOutcome {
        let outcome = self.chord_inner(index);
        if outcome != RevealOutcome::Ignored {
            self.touch();
        }
        outcome
    }

    fn chord_inner(&mut self, index: usize) -> RevealOutcome {
        if self.status != Status::Playing || index >= self.cells.len() {
            return RevealOutcome::Ignored;
        }

        let cell = self.cells[index];
        if !cell.revealed || cell.adjacent == 0 {
            return RevealOutcome::Ignored;
        }

        let mut neighbors = Vec::with_capacity(8);
        self.for_each_neighbor(index, |neighbor| neighbors.push(neighbor));

        let flags = neighbors
            .iter()
            .filter(|&&neighbor| self.cells[neighbor].mark == Mark::Flag)
            .count();
        if flags != cell.adjacent as usize {
            return RevealOutcome::Ignored;
        }

        let targets: Vec<usize> = neighbors
            .iter()
            .copied()
            .filter(|&neighbor| {
                !self.cells[neighbor].revealed && self.cells[neighbor].mark != Mark::Flag
            })
            .collect();
        if targets.is_empty() {
            return RevealOutcome::Ignored;
        }

        if let Some(&mine) = targets.iter().find(|&&neighbor| self.cells[neighbor].mine) {
            self.status = Status::Lost;
            self.exploded = Some(mine);
            return RevealOutcome::Lost { exploded: mine };
        }

        let mut steps = Vec::new();
        for target in targets {
            if self.cells[target].revealed {
                continue;
            }
            steps.extend(self.reveal_flood(target));
        }

        if self.all_safe_revealed() {
            self.finish_win();
            RevealOutcome::Won(steps)
        } else {
            RevealOutcome::Revealed(steps)
        }
    }

    /// Builds a board with fixed mine positions for tests.
    #[cfg(test)]
    pub(crate) fn from_mines(width: usize, height: usize, mines: &[usize]) -> Self {
        let mut board = Board::new(Config {
            width,
            height,
            mines: mines.len(),
        });
        for &index in mines {
            board.cells[index].mine = true;
        }
        for index in 0..board.cells.len() {
            board.cells[index].adjacent = if board.cells[index].mine {
                0
            } else {
                board.count_adjacent_mines(index)
            };
        }
        board.placed = true;
        board.status = Status::Playing;
        board
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn revealed_indices(steps: &[RevealStep]) -> Vec<usize> {
        let mut indices: Vec<_> = steps.iter().map(|step| step.index).collect();
        indices.sort_unstable();
        indices
    }

    #[test]
    fn first_click_is_safe_and_opens_an_area() {
        for seed in 0..40u64 {
            let mut rng = Rng::new(seed.wrapping_mul(0x9e37_79b9));
            let mut board = Board::new(BEGINNER);
            let first = rng.below(board.cells().len());
            let outcome = board.reveal(first, &mut rng);

            assert!(matches!(
                outcome,
                RevealOutcome::Revealed(_) | RevealOutcome::Won(_)
            ));
            assert_eq!(board.status(), Status::Playing);
            assert!(!board.cell(first).mine);
            assert_eq!(board.cell(first).adjacent, 0);
            assert!(board.cell(first).revealed);

            let placed = board.cells().iter().filter(|cell| cell.mine).count();
            assert_eq!(placed, BEGINNER.mines);
        }
    }

    #[test]
    fn first_click_at_corner_is_safe_and_opens() {
        let mut rng = Rng::new(7);
        let mut board = Board::new(EXPERT);
        let outcome = board.reveal(0, &mut rng);

        assert!(matches!(outcome, RevealOutcome::Revealed(_)));
        assert!(!board.cell(0).mine);
        assert_eq!(board.cell(0).adjacent, 0);
        assert_eq!(board.cells().iter().filter(|cell| cell.mine).count(), 99);
    }

    #[test]
    fn flood_fill_skips_flags_and_stops_at_numbers() {
        let mut board = Board::from_mines(5, 5, &[24]);
        board.cells[1].mark = Mark::Flag;

        let outcome = board.reveal(0, &mut Rng::new(1));
        let RevealOutcome::Revealed(steps) = outcome else {
            panic!("expected a normal reveal");
        };

        let indices = revealed_indices(&steps);
        assert!(!indices.contains(&1), "flagged square must stay hidden");
        assert!(!indices.contains(&24), "mine must stay hidden");
        assert_eq!(indices.len(), 23);
        for boundary in [18, 19, 23] {
            assert!(board.cell(boundary).revealed);
            assert_eq!(board.cell(boundary).adjacent, 1);
        }
        assert_eq!(steps[0], RevealStep { index: 0, depth: 0 });
        assert!(steps.iter().any(|step| step.depth > 0));
    }

    #[test]
    fn adjacent_counts_are_correct() {
        let board = Board::from_mines(5, 5, &[0, 6, 12]);
        assert_eq!(board.cell(0).adjacent, 0);
        assert_eq!(board.cell(1).adjacent, 2);
        assert_eq!(board.cell(5).adjacent, 2);
        assert_eq!(board.cell(7).adjacent, 2);
        assert_eq!(board.cell(11).adjacent, 2);
        assert_eq!(board.cell(18).adjacent, 1);
        assert_eq!(board.cell(24).adjacent, 0);
    }

    #[test]
    fn flags_cycle_with_and_without_question_marks() {
        let mut board = Board::from_mines(3, 3, &[0]);
        board.cells[4].revealed = true; // make sure revealed squares ignore marking
        assert!(!board.toggle_mark(4, true));

        assert!(board.toggle_mark(8, true));
        assert_eq!(board.cell(8).mark, Mark::Flag);
        assert!(board.toggle_mark(8, true));
        assert_eq!(board.cell(8).mark, Mark::Question);
        assert!(board.toggle_mark(8, true));
        assert_eq!(board.cell(8).mark, Mark::None);

        assert!(board.toggle_mark(8, false));
        assert_eq!(board.cell(8).mark, Mark::Flag);
        assert!(board.toggle_mark(8, false));
        assert_eq!(board.cell(8).mark, Mark::None);
    }

    #[test]
    fn flagged_square_cannot_be_revealed() {
        let mut board = Board::from_mines(3, 3, &[0]);
        board.cells[8].mark = Mark::Flag;
        let revision = board.revision();

        let outcome = board.reveal(8, &mut Rng::new(1));
        assert_eq!(outcome, RevealOutcome::Ignored);
        assert!(!board.cell(8).revealed);
        assert_eq!(board.revision(), revision);
    }

    #[test]
    fn question_mark_square_can_be_revealed_and_clears_mark() {
        let mut board = Board::from_mines(3, 3, &[4]);
        board.cells[8].mark = Mark::Question;

        let outcome = board.reveal(8, &mut Rng::new(1));
        assert!(matches!(outcome, RevealOutcome::Revealed(_)));
        assert!(board.cell(8).revealed);
        assert_eq!(board.cell(8).mark, Mark::None);
    }

    #[test]
    fn revealing_the_last_safe_square_wins_and_flags_mines() {
        let mut board = Board::from_mines(2, 2, &[0]);
        let rng = &mut Rng::new(1);

        assert!(matches!(board.reveal(1, rng), RevealOutcome::Revealed(_)));
        assert!(matches!(board.reveal(2, rng), RevealOutcome::Revealed(_)));
        assert!(matches!(board.reveal(3, rng), RevealOutcome::Won(_)));

        assert_eq!(board.status(), Status::Won);
        assert_eq!(board.cell(0).mark, Mark::Flag);
        assert_eq!(board.remaining_mines(), 0);
    }

    #[test]
    fn revealing_a_mine_loses() {
        let mut board = Board::from_mines(3, 3, &[0]);
        let outcome = board.reveal(0, &mut Rng::new(1));

        assert_eq!(outcome, RevealOutcome::Lost { exploded: 0 });
        assert_eq!(board.status(), Status::Lost);
        assert_eq!(board.exploded(), Some(0));
        assert_eq!(board.remaining_mines(), 1);

        // Nothing can be done after the game is over.
        assert_eq!(board.reveal(8, &mut Rng::new(1)), RevealOutcome::Ignored);
        assert!(!board.toggle_mark(8, true));
    }

    #[test]
    fn chord_with_matching_flags_reveals_neighbours() {
        let mut board = Board::from_mines(3, 3, &[0]);
        board.cells[4].revealed = true;
        board.cells[0].mark = Mark::Flag;

        let outcome = board.chord(4);
        let RevealOutcome::Won(steps) = outcome else {
            panic!("expected the chord to win the game");
        };

        assert_eq!(steps.len(), 7);
        for index in 1..9 {
            if index != 4 {
                assert!(board.cell(index).revealed);
            }
        }
        assert_eq!(board.status(), Status::Won);
        assert_eq!(board.cell(0).mark, Mark::Flag);
    }

    #[test]
    fn chord_with_too_few_flags_is_ignored() {
        let mut board = Board::from_mines(3, 3, &[0]);
        board.cells[4].revealed = true;
        let revision = board.revision();

        assert_eq!(board.chord(4), RevealOutcome::Ignored);
        assert_eq!(board.revision(), revision);
        assert!(!board.cell(1).revealed);
    }

    #[test]
    fn chord_on_a_wrong_flag_loses() {
        let mut board = Board::from_mines(3, 3, &[0]);
        board.cells[4].revealed = true;
        board.cells[1].mark = Mark::Flag; // wrong flag

        let outcome = board.chord(4);
        assert_eq!(outcome, RevealOutcome::Lost { exploded: 0 });
        assert_eq!(board.status(), Status::Lost);
        assert_eq!(board.exploded(), Some(0));
    }

    #[test]
    fn question_marks_do_not_count_as_flags_for_chording() {
        let mut board = Board::from_mines(3, 3, &[0]);
        board.cells[4].revealed = true;
        board.cells[0].mark = Mark::Flag;
        board.cells[7].mark = Mark::Question;

        // 7 was reached by the flood and its question mark was cleared.
        let RevealOutcome::Won(steps) = board.chord(4) else {
            panic!("expected win");
        };
        assert!(steps.iter().any(|step| step.index == 7));
        assert!(board.cell(7).revealed);
    }

    #[test]
    fn custom_config_is_clamped_to_valid_ranges() {
        let tiny = sanitize_custom(Config {
            width: 1,
            height: 2,
            mines: 1,
        });
        assert_eq!(tiny.width, MIN_WIDTH);
        assert_eq!(tiny.height, MIN_HEIGHT);
        assert_eq!(tiny.mines, MIN_MINES);

        let huge = sanitize_custom(Config {
            width: 99,
            height: 99,
            mines: 9999,
        });
        assert_eq!(huge.width, MAX_WIDTH);
        assert_eq!(huge.height, MAX_HEIGHT);
        assert_eq!(huge.mines, max_mines(MAX_WIDTH, MAX_HEIGHT));

        let dense = sanitize_custom(Config {
            width: 9,
            height: 9,
            mines: 1000,
        });
        assert_eq!(dense.mines, max_mines(9, 9));
    }

    #[test]
    fn dense_custom_board_still_places_mines_around_first_click() {
        let config = sanitize_custom(Config {
            width: 9,
            height: 9,
            mines: 72,
        });
        let mut rng = Rng::new(3);
        let mut board = Board::new(config);

        assert!(matches!(
            board.reveal(40, &mut rng),
            RevealOutcome::Revealed(_) | RevealOutcome::Won(_)
        ));
        assert_eq!(board.cells().iter().filter(|cell| cell.mine).count(), 72);
        for index in 0..81 {
            let dx = (index % 9) as i32 - 4;
            let dy = (index / 9) as i32 - 4;
            if dx.abs() <= 1 && dy.abs() <= 1 {
                assert!(!board.cell(index).mine);
            }
        }
    }
}
