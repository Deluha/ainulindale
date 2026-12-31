//! Draws a land from two sides, for checking by eye. The real look comes in step 2.2.

use engine::globe::Globe;
use engine::land::Heights;
use engine::vector::{Vector, cross, dot, unit};

pub struct Picture {
    pub width: usize,
    pub height: usize,
    /// Red, green and blue for every pixel, row by row.
    pub pixels: Vec<u8>,
}

type Colour = [f64; 3];

const BACKGROUND: Colour = [5.0, 6.0, 14.0];
const VOICE: Colour = [255.0, 214.0, 140.0];

/// Heights in standard deviations, and their colours. Sea level is 0.
const COLOURS: [(f64, Colour); 9] = [
    (-3.0, [6.0, 16.0, 58.0]),
    (-1.2, [12.0, 40.0, 104.0]),
    (-0.3, [32.0, 92.0, 148.0]),
    (0.0, [66.0, 140.0, 172.0]),
    (0.0, [92.0, 136.0, 66.0]),
    (0.5, [138.0, 140.0, 82.0]),
    (1.2, [146.0, 112.0, 82.0]),
    (2.0, [168.0, 148.0, 134.0]),
    (2.6, [246.0, 246.0, 248.0]),
];

/// Two views, side by side: one from the x axis with north up, and one from behind.
/// Dots mark the places the voice sang from.
pub fn draw(globe: &Globe, heights: &Heights, sung_from: &[Vector], size: usize) -> Picture {
    let mut picture = Picture {
        width: 2 * size,
        height: size,
        pixels: vec![0; 2 * size * size * 3],
    };
    let radius = 0.47 * size as f64;
    let middle = size as f64 / 2.0;
    let slopes = slopes(globe, &heights.above_sea);
    for (view, towards) in [1.0, -1.0].into_iter().enumerate() {
        // Right, up and towards the viewer.
        let right = [0.0, towards, 0.0];
        let out = [towards, 0.0, 0.0];
        let light = unit([0.55 * towards, -0.55 * towards, 0.63]);
        let mut near = 0;
        for row in 0..size {
            for column in 0..size {
                let x = (column as f64 + 0.5 - middle) / radius;
                let z = (middle - row as f64 - 0.5) / radius;
                let square = x * x + z * z;
                let mut colour = BACKGROUND;
                if square < 1.0 {
                    let y = (1.0 - square).sqrt();
                    let point = [right[0] * x + out[0] * y, right[1] * x + out[1] * y, z];
                    near = globe.nearest(point, near);
                    let corners = around(globe, near, point);
                    let mix = |f: &dyn Fn(usize) -> f64| {
                        corners.iter().map(|&(i, share)| share * f(i)).sum::<f64>()
                    };
                    let height = mix(&|i| heights.above_sea[i]);
                    let slope: Vector = std::array::from_fn(|k| mix(&|i| slopes[i][k]));
                    let relief = if height > 0.0 { 0.11 } else { 0.02 };
                    let surface = unit(std::array::from_fn(|k| point[k] - relief * slope[k]));
                    let brightness = 0.35 + 0.8 * dot(surface, light).max(0.0);
                    colour = colour_at(height).map(|c| c * brightness);
                    let dot_size = (5.0 / radius).cos();
                    if sung_from.iter().any(|&place| dot(place, point) > dot_size) {
                        colour = VOICE;
                    }
                }
                let at = (row * 2 * size + view * size + column) * 3;
                for (k, c) in colour.into_iter().enumerate() {
                    picture.pixels[at + k] = c.clamp(0.0, 255.0) as u8;
                }
            }
        }
    }
    picture
}

/// The corners of the triangle that holds a point, and how close it is to each.
fn around(globe: &Globe, near: usize, point: Vector) -> [(usize, f64); 3] {
    let a = globe.places[near];
    let mut best = [(near, 1.0), (near, 0.0), (near, 0.0)];
    let mut best_least = f64::MIN;
    for &i in &globe.neighbours[near] {
        for &j in &globe.neighbours[near] {
            if i >= j || globe.neighbours[i as usize].binary_search(&j).is_err() {
                continue;
            }
            let (b, c) = (globe.places[i as usize], globe.places[j as usize]);
            let whole = dot(a, cross(b, c));
            let shares = [
                dot(point, cross(b, c)) / whole,
                dot(point, cross(c, a)) / whole,
                dot(point, cross(a, b)) / whole,
            ];
            let least = shares.into_iter().fold(f64::MAX, f64::min);
            if least > best_least {
                best_least = least;
                let shares = shares.map(|s| s.max(0.0));
                let sum: f64 = shares.iter().sum();
                best = [
                    (near, shares[0] / sum),
                    (i as usize, shares[1] / sum),
                    (j as usize, shares[2] / sum),
                ];
            }
        }
    }
    best
}

/// The direction and steepness of the climb at every place, from its neighbours.
fn slopes(globe: &Globe, h: &[f64]) -> Vec<Vector> {
    let slope = |place: usize| {
        let here = globe.places[place];
        let mut slope = [0.0; 3];
        let list = &globe.neighbours[place];
        for &n in list {
            let there = globe.places[n as usize];
            let step: Vector = std::array::from_fn(|k| there[k] - here[k]);
            let climb = 2.0 * (h[n as usize] - h[place]) / dot(step, step) / list.len() as f64;
            for k in 0..3 {
                slope[k] += climb * step[k];
            }
        }
        slope
    };
    (0..h.len()).map(slope).collect()
}

fn colour_at(height: f64) -> Colour {
    if height <= COLOURS[0].0 {
        return COLOURS[0].1;
    }
    for pair in COLOURS.windows(2) {
        let ((low, a), (high, b)) = (pair[0], pair[1]);
        if height <= high && high > low {
            let way = (height - low) / (high - low);
            return std::array::from_fn(|k| a[k] + way * (b[k] - a[k]));
        }
    }
    COLOURS[COLOURS.len() - 1].1
}
