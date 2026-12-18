use crate::Vector;

/// The shell fitted on the die, which decides how a resting position maps to
/// a face value.
///
/// The die itself does not know its shell: the host chooses it and uses
/// [`Shell::face`] to read stable events.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Shell {
    /// Six-sided die (no extra shell). Faces 1 to 6.
    #[default]
    D6,
    /// Twenty-sided shell. Faces 1 to 20.
    D20,
    /// Ten-sided shell. Faces 0 to 9.
    D10,
    /// Ten-sided percentile shell. Faces 0, 10, 20 … 90.
    D10X,
    /// Four-sided shell. Faces 1 to 4.
    D4,
    /// Eight-sided shell. Faces 1 to 8.
    D8,
    /// Twelve-sided shell. Faces 1 to 12.
    D12,
}

const fn v(x: i8, y: i8, z: i8) -> Vector {
    Vector::new(x, y, z)
}

/// Resting vector of each face of the bare die, face `i + 1` at index `i`.
const D6_VECTORS: [Vector; 6] = [
    v(-64, 0, 0),
    v(0, 0, 64),
    v(0, 64, 0),
    v(0, -64, 0),
    v(0, 0, -64),
    v(64, 0, 0),
];

/// Resting vectors of the twenty-sided shells (D20, D10, D10X).
const D20_VECTORS: [Vector; 20] = [
    v(-64, 0, -22),
    v(42, -42, 40),
    v(0, 22, -64),
    v(0, 22, 64),
    v(-42, -42, 42),
    v(22, 64, 0),
    v(-42, -42, -42),
    v(64, 0, -22),
    v(-22, 64, 0),
    v(42, -42, -42),
    v(-42, 42, 42),
    v(22, -64, 0),
    v(-64, 0, 22),
    v(42, 42, 42),
    v(-22, -64, 0),
    v(42, 42, -42),
    v(0, -22, -64),
    v(0, -22, 64),
    v(-42, 42, -42),
    v(64, 0, 22),
];

/// Resting vectors of the twenty-four-position shells (D4, D8, D12).
const D24_VECTORS: [Vector; 24] = [
    v(20, -60, -20),
    v(20, 0, 60),
    v(-40, -40, 40),
    v(-60, 0, 20),
    v(40, 20, 40),
    v(-20, -60, -20),
    v(20, 60, 20),
    v(-40, 20, -40),
    v(-40, 40, 40),
    v(-20, 0, 60),
    v(-20, -60, 20),
    v(60, 0, 20),
    v(-60, 0, -20),
    v(20, 60, -20),
    v(20, 0, -60),
    v(40, -20, -40),
    v(-20, 60, -20),
    v(-40, -40, -40),
    v(40, -20, 40),
    v(20, -60, 20),
    v(60, 0, -20),
    v(40, 20, -40),
    v(-20, 0, -60),
    v(-20, 60, 20),
];

const D10_FACES: [u8; 20] = [8, 2, 6, 1, 4, 3, 9, 0, 7, 5, 5, 7, 0, 9, 3, 4, 1, 6, 2, 8];
const D4_FACES: [u8; 24] = [
    3, 1, 4, 1, 4, 4, 1, 4, 2, 3, 1, 1, 1, 4, 2, 3, 3, 2, 2, 2, 4, 1, 3, 2,
];
const D8_FACES: [u8; 24] = [
    3, 3, 6, 1, 2, 8, 1, 1, 4, 7, 5, 5, 4, 4, 2, 5, 7, 7, 8, 2, 8, 3, 6, 6,
];
const D12_FACES: [u8; 24] = [
    1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12,
];

/// Index of the reference vector closest to `vector`.
fn nearest(vectors: &[Vector], vector: &Vector) -> usize {
    let mut best = 0;
    let mut best_distance = u32::MAX;
    for (index, reference) in vectors.iter().enumerate() {
        let distance = reference.distance_squared(vector);
        if distance < best_distance {
            best = index;
            best_distance = distance;
        }
    }
    best
}

impl Shell {
    /// Every shell, in the order of their protocol codes.
    pub const ALL: [Self; 7] = [
        Self::D6,
        Self::D20,
        Self::D10,
        Self::D10X,
        Self::D4,
        Self::D8,
        Self::D12,
    ];

    /// Face value shown by a die at rest whose accelerometer reads `vector`.
    pub fn face(self, vector: Vector) -> u8 {
        // Indexes from `nearest` are 0-based, so they fit every table below.
        match self {
            Self::D6 => nearest(&D6_VECTORS, &vector) as u8 + 1,
            Self::D20 => nearest(&D20_VECTORS, &vector) as u8 + 1,
            Self::D10 => D10_FACES[nearest(&D20_VECTORS, &vector)],
            Self::D10X => D10_FACES[nearest(&D20_VECTORS, &vector)] * 10,
            Self::D4 => D4_FACES[nearest(&D24_VECTORS, &vector)],
            Self::D8 => D8_FACES[nearest(&D24_VECTORS, &vector)],
            Self::D12 => D12_FACES[nearest(&D24_VECTORS, &vector)],
        }
    }

    /// Number of faces of the shell.
    pub const fn sides(self) -> u8 {
        match self {
            Self::D6 => 6,
            Self::D20 => 20,
            Self::D10 | Self::D10X => 10,
            Self::D4 => 4,
            Self::D8 => 8,
            Self::D12 => 12,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_vectors_give_their_face() {
        for (i, vector) in D6_VECTORS.iter().enumerate() {
            assert_eq!(Shell::D6.face(*vector), i as u8 + 1);
        }
        for (i, vector) in D20_VECTORS.iter().enumerate() {
            assert_eq!(Shell::D20.face(*vector), i as u8 + 1);
        }
    }

    #[test]
    fn noisy_vectors_give_the_nearest_face() {
        assert_eq!(Shell::D6.face(Vector::new(-58, 5, -3)), 1);
        assert_eq!(Shell::D6.face(Vector::new(2, -1, 61)), 2);
        assert_eq!(Shell::D6.face(Vector::new(60, 4, 4)), 6);
    }

    #[test]
    fn transformed_shells() {
        // D20 position 1 is face 8 on a D10 and 80 on a D10X.
        assert_eq!(Shell::D10.face(D20_VECTORS[0]), 8);
        assert_eq!(Shell::D10X.face(D20_VECTORS[0]), 80);
        assert_eq!(Shell::D10.face(D20_VECTORS[7]), 0);
        // D24 position 3.
        assert_eq!(Shell::D4.face(D24_VECTORS[2]), 4);
        assert_eq!(Shell::D8.face(D24_VECTORS[2]), 6);
        assert_eq!(Shell::D12.face(D24_VECTORS[2]), 3);
    }

    #[test]
    fn every_face_is_reachable() {
        for shell in Shell::ALL {
            let vectors: &[Vector] = match shell {
                Shell::D6 => &D6_VECTORS,
                Shell::D20 | Shell::D10 | Shell::D10X => &D20_VECTORS,
                _ => &D24_VECTORS,
            };
            let mut seen = [false; 100];
            for vector in vectors {
                seen[usize::from(shell.face(*vector))] = true;
            }
            assert_eq!(
                seen.iter().filter(|s| **s).count(),
                usize::from(shell.sides()),
                "{shell:?}"
            );
        }
    }
}
