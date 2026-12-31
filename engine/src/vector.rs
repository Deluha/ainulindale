//! Points on a sphere of radius 1, and rotations.

pub type Vector = [f64; 3];

pub fn dot(a: Vector, b: Vector) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn cross(a: Vector, b: Vector) -> Vector {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// Scales a vector to length 1.
pub fn unit(v: Vector) -> Vector {
    let length = libm::sqrt(dot(v, v));
    [v[0] / length, v[1] / length, v[2] / length]
}

/// The place at a latitude and longitude in degrees. Longitude runs from the x axis
/// towards the y axis, and north is z.
pub fn from_degrees(latitude: f64, longitude: f64) -> Vector {
    let radians = core::f64::consts::PI / 180.0;
    let (lat, lon) = (latitude * radians, longitude * radians);
    let across = libm::cos(lat);
    [
        across * libm::cos(lon),
        across * libm::sin(lon),
        libm::sin(lat),
    ]
}

/// Two half turns, one after the other. Together they make any rotation, and unlike the
/// usual formula they stay exact when the two places are almost opposite.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rotation {
    first: Vector,
    second: Vector,
}

impl Rotation {
    /// Half a turn and back.
    pub const NONE: Rotation = Rotation {
        first: [0.0, 0.0, 1.0],
        second: [0.0, 0.0, 1.0],
    };

    /// The shortest rotation that carries `from` to `to`, both of length 1.
    ///
    /// Opposite places have no single shortest rotation. Then we make a half turn in the
    /// plane that holds `from` and the z axis (or the x axis, if `from` is near a pole).
    pub fn shortest(from: Vector, to: Vector) -> Rotation {
        let mut between = [from[0] + to[0], from[1] + to[1], from[2] + to[2]];
        if dot(between, between) < 1e-20 {
            let helper = if from[2].abs() < 0.9 {
                [0.0, 0.0, 1.0]
            } else {
                [1.0, 0.0, 0.0]
            };
            between = cross(from, cross(helper, from));
        }
        Rotation {
            first: from,
            second: unit(between),
        }
    }

    pub fn turn(&self, v: Vector) -> Vector {
        half_turn(half_turn(v, self.first), self.second)
    }
}

fn half_turn(v: Vector, axis: Vector) -> Vector {
    let twice = 2.0 * dot(v, axis);
    [
        twice * axis[0] - v[0],
        twice * axis[1] - v[1],
        twice * axis[2] - v[2],
    ]
}
