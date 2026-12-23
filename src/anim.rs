use std::time::Instant;

use crate::game::RevealStep;

const STEP_MS: f32 = 16.0;
const FADE_MS: f32 = 120.0;
const MAX_DELAY_MS: f32 = 480.0;

/// Animates newly revealed squares. The cascade order (BFS depth) becomes a
/// per-square delay, so a flood fill ripples outwards.
#[derive(Debug, Clone)]
pub struct RevealAnim {
    started: Instant,
    entries: Vec<(usize, f32)>,
    total_ms: f32,
}

impl RevealAnim {
    pub fn new(started: Instant, steps: &[RevealStep]) -> Self {
        let entries: Vec<(usize, f32)> = steps
            .iter()
            .map(|step| (step.index, (step.depth as f32 * STEP_MS).min(MAX_DELAY_MS)))
            .collect();
        let max_delay = entries
            .iter()
            .map(|&(_, delay)| delay)
            .fold(0.0f32, f32::max);

        Self {
            started,
            entries,
            total_ms: max_delay + FADE_MS,
        }
    }

    pub fn entries(&self) -> &[(usize, f32)] {
        &self.entries
    }

    pub fn elapsed_ms(&self, now: Instant) -> f32 {
        now.saturating_duration_since(self.started).as_secs_f32() * 1000.0
    }

    /// Progress (0..1) of a square's reveal animation, or `None` if the square
    /// is not animating (or has finished).
    pub fn progress(&self, index: usize, elapsed_ms: f32) -> Option<f32> {
        let &(_, delay) = self.entries.iter().find(|&&(i, _)| i == index)?;
        let progress = ((elapsed_ms - delay) / FADE_MS).clamp(0.0, 1.0);
        if progress < 1.0 { Some(progress) } else { None }
    }

    pub fn is_finished(&self, now: Instant) -> bool {
        self.elapsed_ms(now) >= self.total_ms
    }
}
