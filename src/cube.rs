//! Cube geometry definitions

use crate::math::Vec3;

/// 8 vertices of a unit cube centered at origin
/// Coordinates range from -1 to 1
pub const VERTICES: [Vec3; 8] = [
    [-1.0, -1.0, -1.0], // 0: back-bottom-left
    [1.0, -1.0, -1.0],  // 1: back-bottom-right
    [1.0, 1.0, -1.0],   // 2: back-top-right
    [-1.0, 1.0, -1.0],  // 3: back-top-left
    [-1.0, -1.0, 1.0],  // 4: front-bottom-left
    [1.0, -1.0, 1.0],   // 5: front-bottom-right
    [1.0, 1.0, 1.0],    // 6: front-top-right
    [-1.0, 1.0, 1.0],   // 7: front-top-left
];

/// 12 edges connecting the vertices
/// Each edge is defined by two vertex indices
pub const EDGES: [(usize, usize); 12] = [
    // Back face
    (0, 1),
    (1, 2),
    (2, 3),
    (3, 0),
    // Front face
    (4, 5),
    (5, 6),
    (6, 7),
    (7, 4),
    // Connecting edges (back to front)
    (0, 4),
    (1, 5),
    (2, 6),
    (3, 7),
];

/// Scale vertices by a given factor
pub fn scale_vertices(vertices: &[Vec3], scale: f64) -> Vec<Vec3> {
    vertices
        .iter()
        .map(|[x, y, z]| [x * scale, y * scale, z * scale])
        .collect()
}
