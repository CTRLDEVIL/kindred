use std::sync::OnceLock;

pub const BLUE_NOISE_SIDE: usize = 64;
const KERNEL_SIGMA: f32 = 1.5;
const KERNEL_RADIUS: i32 = 6;
const PROTOTYPE_ONES_DIVISOR: usize = 10;
const GENERATOR_SEED: u32 = 0x2545_F491;
const RELAX_PASS_LIMIT: usize = BLUE_NOISE_SIDE * BLUE_NOISE_SIDE;
const KERNEL_SIDE: usize = (KERNEL_RADIUS * 2 + 1) as usize;
const CELL_COUNT: usize = BLUE_NOISE_SIDE * BLUE_NOISE_SIDE;

static BLUE_NOISE_TABLE: OnceLock<Vec<f32>> = OnceLock::new();

struct Pattern {
    ones: Vec<bool>,
    energy: Vec<f32>,
}

impl Pattern {
    fn toggle(&mut self, kernel: &[f32], cell: usize, set: bool) {
        self.ones[cell] = set;
        let sign = if set { 1.0 } else { -1.0 };
        let (x, y) = (
            (cell % BLUE_NOISE_SIDE) as i32,
            (cell / BLUE_NOISE_SIDE) as i32,
        );
        let side = BLUE_NOISE_SIDE as i32;
        for dy in -KERNEL_RADIUS..=KERNEL_RADIUS {
            for dx in -KERNEL_RADIUS..=KERNEL_RADIUS {
                let target = (y + dy).rem_euclid(side) * side + (x + dx).rem_euclid(side);
                let weight = kernel
                    [(dy + KERNEL_RADIUS) as usize * KERNEL_SIDE + (dx + KERNEL_RADIUS) as usize];
                self.energy[target as usize] += sign * weight;
            }
        }
    }

    fn tightest_cluster(&self) -> usize {
        self.extreme_cell(true, true)
    }

    fn largest_void(&self) -> usize {
        self.extreme_cell(false, false)
    }

    fn extreme_cell(&self, among_ones: bool, highest: bool) -> usize {
        let mut best: Option<usize> = None;
        for cell in 0..CELL_COUNT {
            if self.ones[cell] != among_ones {
                continue;
            }
            let better = best.is_none_or(|current| {
                if highest {
                    self.energy[cell] > self.energy[current]
                } else {
                    self.energy[cell] < self.energy[current]
                }
            });
            if better {
                best = Some(cell);
            }
        }
        best.expect("the pattern has cells of both kinds")
    }
}

/// A tiled blue-noise threshold in `[-0.5, 0.5)`, made once by void-and-cluster.
pub fn blue_noise_at(x: usize, y: usize) -> f32 {
    let table = BLUE_NOISE_TABLE.get_or_init(generate_table);
    table[(y % BLUE_NOISE_SIDE) * BLUE_NOISE_SIDE + x % BLUE_NOISE_SIDE]
}

fn kernel() -> Vec<f32> {
    (0..KERNEL_SIDE * KERNEL_SIDE)
        .map(|index| {
            let dx = (index % KERNEL_SIDE) as f32 - KERNEL_RADIUS as f32;
            let dy = (index / KERNEL_SIDE) as f32 - KERNEL_RADIUS as f32;
            (-(dx * dx + dy * dy) / (2.0 * KERNEL_SIGMA * KERNEL_SIGMA)).exp()
        })
        .collect()
}

fn prototype(kernel: &[f32]) -> Pattern {
    let mut pattern = Pattern {
        ones: vec![false; CELL_COUNT],
        energy: vec![0.0; CELL_COUNT],
    };
    let mut state = GENERATOR_SEED;
    let mut placed = 0;
    while placed < CELL_COUNT / PROTOTYPE_ONES_DIVISOR {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        let cell = state as usize % CELL_COUNT;
        if !pattern.ones[cell] {
            pattern.toggle(kernel, cell, true);
            placed += 1;
        }
    }
    for _ in 0..RELAX_PASS_LIMIT {
        let cluster = pattern.tightest_cluster();
        pattern.toggle(kernel, cluster, false);
        let void = pattern.largest_void();
        pattern.toggle(kernel, void, true);
        if void == cluster {
            break;
        }
    }
    pattern
}

fn generate_table() -> Vec<f32> {
    let kernel = kernel();
    let start = prototype(&kernel);
    let mut ranks = vec![0usize; CELL_COUNT];
    let mut shrinking = Pattern {
        ones: start.ones.clone(),
        energy: start.energy.clone(),
    };
    let ones_at_start = shrinking.ones.iter().filter(|&&one| one).count();
    for rank in (0..ones_at_start).rev() {
        let cluster = shrinking.tightest_cluster();
        ranks[cluster] = rank;
        shrinking.toggle(&kernel, cluster, false);
    }
    let mut growing = start;
    for rank in ones_at_start..CELL_COUNT {
        let void = growing.largest_void();
        ranks[void] = rank;
        growing.toggle(&kernel, void, true);
    }
    ranks
        .into_iter()
        .map(|rank| (rank as f32 + 0.5) / CELL_COUNT as f32 - 0.5)
        .collect()
}
