const MAX_TICKS: f32 = 100_000.0;

#[derive(Debug, Clone, Copy)]
pub(super) struct SliderScale {
    min: f32,
    max: f32,
    step: f32,
    whole: bool,
}

impl SliderScale {
    pub(super) fn new(min: f32, max: f32, step: f32) -> Self {
        let max = if max > min { max } else { min + 1.0 };
        let step = if step.is_finite() && step > 0.0 {
            step
        } else {
            1.0
        };
        let whole = step == 1.0 && min.fract() == 0.0 && max.fract() == 0.0;
        Self {
            min,
            max,
            step,
            whole,
        }
    }

    pub(super) fn is_whole(&self) -> bool {
        self.whole
    }

    pub(super) fn tick_range(&self) -> (i32, i32) {
        if self.whole {
            (self.min as i32, self.max as i32)
        } else {
            (
                0,
                ((self.max - self.min) / self.step)
                    .round()
                    .clamp(1.0, MAX_TICKS) as i32,
            )
        }
    }

    pub(super) fn tick_for(&self, value: f32) -> i32 {
        let (low, high) = self.tick_range();
        let tick = if self.whole {
            value.round()
        } else {
            ((value - self.min) / self.step).round()
        };
        (tick as i32).clamp(low, high)
    }

    pub(super) fn value_at(&self, tick: i32) -> f32 {
        if self.whole {
            tick as f32
        } else {
            (self.min + tick as f32 * self.step).min(self.max)
        }
    }

    pub(super) fn describe(&self, value: f32) -> String {
        let step_text = format!("{}", self.step);
        let decimals = step_text.split_once('.').map_or(0, |(_, tail)| tail.len());
        format!("{value:.decimals$}")
    }
}
