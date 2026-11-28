use std::collections::VecDeque;
use std::time::{Duration, Instant};

const RATE_WINDOW: Duration = Duration::from_secs(5);
const MIN_RATE_SPAN: Duration = Duration::from_millis(500);

#[derive(Clone, Debug, Default)]
pub struct RateTracker {
    samples: VecDeque<(Instant, u64)>,
}

impl RateTracker {
    pub fn record(&mut self, now: Instant, done: u64) {
        if self.samples.back().is_some_and(|(_, last)| done < *last) {
            self.samples.clear();
        }
        self.samples.push_back((now, done));
        while self.samples.len() > 2
            && self
                .samples
                .get(1)
                .is_some_and(|(second, _)| now.saturating_duration_since(*second) >= RATE_WINDOW)
        {
            self.samples.pop_front();
        }
    }

    pub fn per_second(&self) -> Option<f64> {
        let (first_at, first_done) = *self.samples.front()?;
        let (last_at, last_done) = *self.samples.back()?;
        let span = last_at.saturating_duration_since(first_at);
        if span < MIN_RATE_SPAN {
            return None;
        }
        Some((last_done - first_done) as f64 / span.as_secs_f64())
    }

    pub fn eta(&self, done: u64, total: u64) -> Option<Duration> {
        let rate = self.per_second().filter(|rate| *rate > 0.0)?;
        if total <= done {
            return None;
        }
        Some(Duration::from_secs_f64((total - done) as f64 / rate))
    }
}
