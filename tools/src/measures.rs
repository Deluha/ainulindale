//! What the reference test measures, as `docs/DESIGN.md` describes it.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use engine::globe::Globe;
use engine::land::Heights;
use engine::vector::{Vector, dot};

/// The Earth's surface in million square kilometres.
const SURFACE: f64 = 510.0;

#[derive(Clone, Copy, Debug)]
pub struct Measures {
    pub symmetry: f64,
    pub largest_river: f64,
    pub highest_peak: f64,
    /// As a share of all land.
    pub largest_landmass: f64,
    pub coast: f64,
    /// Missing when nobody sang.
    pub ground_where_you_sing: Option<f64>,
}

impl Measures {
    pub const NAMES: [&str; 6] = ["symmetry", "river", "peak", "landmass", "coast", "ground"];

    pub fn of(globe: &Globe, heights: &Heights, sung_from: &[Vector]) -> Measures {
        let h = &heights.above_sea;
        Measures {
            symmetry: symmetry(globe, h),
            largest_river: largest_river(globe, h),
            highest_peak: 1.3 * h.iter().copied().fold(f64::MIN, f64::max),
            largest_landmass: largest_landmass(globe, h),
            coast: coast(globe, h),
            ground_where_you_sing: (!sung_from.is_empty()).then(|| {
                let total: f64 = sung_from.iter().map(|&p| ground(globe, heights, p)).sum();
                total / sung_from.len() as f64
            }),
        }
    }

    /// In the order of [`Measures::NAMES`].
    pub fn values(&self) -> [Option<f64>; 6] {
        [
            Some(self.symmetry),
            Some(self.largest_river),
            Some(self.highest_peak),
            Some(self.largest_landmass),
            Some(self.coast),
            self.ground_where_you_sing,
        ]
    }
}

pub fn median(values: Vec<f64>) -> f64 {
    quantile(values, 0.5)
}

/// The value that a share of all values lie below, between two values if need be.
pub fn quantile(mut values: Vec<f64>, share: f64) -> f64 {
    values.sort_by(f64::total_cmp);
    let position = share * (values.len() - 1) as f64;
    let below = position as usize;
    let above = (below + 1).min(values.len() - 1);
    values[below] + (position - below as f64) * (values[above] - values[below])
}

/// The median of each measure over several songs.
pub fn medians(all: &[Measures]) -> [Option<f64>; 6] {
    std::array::from_fn(|i| {
        let values: Option<Vec<f64>> = all.iter().map(|m| m.values()[i]).collect();
        values.map(median)
    })
}

fn symmetry(globe: &Globe, h: &[f64]) -> f64 {
    let turned: Vec<f64> = globe
        .places
        .iter()
        .map(|&[x, y, z]| h[globe.nearest([-y, x, z], 0)])
        .collect();
    correlation(h, &turned)
}

fn correlation(a: &[f64], b: &[f64]) -> f64 {
    let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
    let (mean_a, mean_b) = (mean(a), mean(b));
    let (mut ab, mut aa, mut bb) = (0.0, 0.0, 0.0);
    for (x, y) in a.iter().zip(b) {
        let (x, y) = (x - mean_a, y - mean_b);
        ab += x * y;
        aa += x * x;
        bb += y * y;
    }
    ab / (aa * bb).sqrt()
}

fn largest_river(globe: &Globe, h: &[f64]) -> f64 {
    #[derive(PartialEq)]
    struct Level(f64);
    impl Eq for Level {}
    impl Ord for Level {
        fn cmp(&self, other: &Self) -> std::cmp::Ordering {
            self.0.total_cmp(&other.0)
        }
    }
    impl PartialOrd for Level {
        fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
            Some(self.cmp(other))
        }
    }

    let count = h.len();
    let mut drains_to = vec![usize::MAX; count];
    let mut reached = vec![false; count];
    let mut waiting = BinaryHeap::new();
    for place in 0..count {
        let touches_land = globe.neighbours[place].iter().any(|&n| h[n as usize] > 0.0);
        if h[place] <= 0.0 && touches_land {
            reached[place] = true;
            waiting.push(Reverse((Level(0.0), place)));
        }
    }
    let mut order = Vec::new();
    while let Some(Reverse((Level(level), place))) = waiting.pop() {
        order.push(place);
        for &next in &globe.neighbours[place] {
            let next = next as usize;
            // Open sea is never reached: rivers end at the coast.
            if !reached[next] && h[next] > 0.0 {
                reached[next] = true;
                drains_to[next] = place;
                waiting.push(Reverse((Level(h[next].max(level)), next)));
            }
        }
    }
    let mut upstream = vec![1usize; count];
    let mut largest = 0;
    for &place in order.iter().rev().filter(|&&place| h[place] > 0.0) {
        largest = largest.max(upstream[place]);
        upstream[drains_to[place]] += upstream[place];
    }
    largest as f64 / count as f64 * SURFACE
}

fn largest_landmass(globe: &Globe, h: &[f64]) -> f64 {
    let land = h.iter().filter(|&&x| x > 0.0).count();
    let mut seen = vec![false; h.len()];
    let mut largest = 0;
    for start in 0..h.len() {
        if seen[start] || h[start] <= 0.0 {
            continue;
        }
        seen[start] = true;
        let mut size = 0;
        let mut waiting = vec![start];
        while let Some(place) = waiting.pop() {
            size += 1;
            for &next in &globe.neighbours[place] {
                let next = next as usize;
                if !seen[next] && h[next] > 0.0 {
                    seen[next] = true;
                    waiting.push(next);
                }
            }
        }
        largest = largest.max(size);
    }
    largest as f64 / land as f64
}

fn coast(globe: &Globe, h: &[f64]) -> f64 {
    let land: Vec<usize> = (0..h.len()).filter(|&p| h[p] > 0.0).collect();
    let is_sea = |&&n: &&u32| h[n as usize] <= 0.0;
    let edges: usize = land
        .iter()
        .map(|&p| globe.neighbours[p].iter().filter(is_sea).count())
        .sum();
    edges as f64 / land.len() as f64
}

/// The average height within 15 degrees of a place, against the average of the globe.
fn ground(globe: &Globe, heights: &Heights, place: Vector) -> f64 {
    let within = 15f64.to_radians().cos();
    let near: Vec<f64> = globe
        .places
        .iter()
        .zip(&heights.above_sea)
        .filter(|(p, _)| dot(**p, place) >= within)
        .map(|(_, h)| h + heights.sea_level)
        .collect();
    near.iter().sum::<f64>() / near.len() as f64
}
