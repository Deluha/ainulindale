//! The places on the globe: an icosahedron, evenly divided.

use alloc::collections::BTreeMap;
use alloc::vec;
use alloc::vec::Vec;

use crate::vector::{Vector, dot, unit};

pub struct Globe {
    pub places: Vec<Vector>,
    /// The places joined to each place by an edge, in rising order.
    pub neighbours: Vec<Vec<u32>>,
    pub triangles: Vec<[u32; 3]>,
}

impl Globe {
    /// The divisions used while a song is sung. They give 10,242 places. Step 1.5 of
    /// the roadmap settles this for good.
    pub const LIVE_DIVISIONS: u32 = 5;

    /// Splits every triangle of an icosahedron into four, `divisions` times.
    pub fn new(divisions: u32) -> Globe {
        let phi = (1.0 + libm::sqrt(5.0)) / 2.0;
        let mut places = Vec::new();
        for a in [-1.0, 1.0] {
            for b in [-phi, phi] {
                places.push(unit([0.0, a, b]));
                places.push(unit([a, b, 0.0]));
                places.push(unit([b, 0.0, a]));
            }
        }

        // Neighbouring corners are the only pairs less than 90 degrees apart.
        let near = |a: usize, b: usize| dot(places[a], places[b]) > 0.0;
        let mut triangles = Vec::new();
        for a in 0..12 {
            for b in a + 1..12 {
                for c in b + 1..12 {
                    if near(a, b) && near(b, c) && near(a, c) {
                        triangles.push([a as u32, b as u32, c as u32]);
                    }
                }
            }
        }

        for _ in 0..divisions {
            let mut middles = BTreeMap::new();
            let mut middle = |a: u32, b: u32| {
                *middles.entry((a.min(b), a.max(b))).or_insert_with(|| {
                    let (p, q) = (places[a as usize], places[b as usize]);
                    places.push(unit([p[0] + q[0], p[1] + q[1], p[2] + q[2]]));
                    places.len() as u32 - 1
                })
            };
            triangles = triangles
                .into_iter()
                .flat_map(|[a, b, c]| {
                    let (ab, bc, ca) = (middle(a, b), middle(b, c), middle(c, a));
                    [[a, ab, ca], [b, bc, ab], [c, ca, bc], [ab, bc, ca]]
                })
                .collect();
        }

        let mut neighbours = vec![Vec::new(); places.len()];
        for &[a, b, c] in &triangles {
            for (from, to) in [(a, b), (b, c), (c, a)] {
                neighbours[from as usize].push(to);
                neighbours[to as usize].push(from);
            }
        }
        for list in &mut neighbours {
            list.sort_unstable();
            list.dedup();
        }

        Globe {
            places,
            neighbours,
            triangles,
        }
    }

    /// The place nearest to a point, found by walking there from `start`. Starting
    /// close by is faster, but never changes the answer.
    pub fn nearest(&self, point: Vector, start: usize) -> usize {
        let mut here = start;
        let mut closeness = dot(self.places[here], point);
        loop {
            let from = here;
            for &next in &self.neighbours[from] {
                let c = dot(self.places[next as usize], point);
                if c > closeness {
                    (here, closeness) = (next as usize, c);
                }
            }
            if here == from {
                return here;
            }
        }
    }
}
