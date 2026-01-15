//! 3D Math utilities for rotation and transformation

/// A 3D vector represented as [x, y, z]
pub type Vec3 = [f64; 3];

/// A 3x3 matrix for transformations
pub type Matrix3x3 = [[f64; 3]; 3];

/// Multiply a 3x3 matrix by a 3D vector
pub fn multiply_matrix_vector(matrix: &Matrix3x3, vec: &Vec3) -> Vec3 {
    [
        matrix[0][0] * vec[0] + matrix[0][1] * vec[1] + matrix[0][2] * vec[2],
        matrix[1][0] * vec[0] + matrix[1][1] * vec[1] + matrix[1][2] * vec[2],
        matrix[2][0] * vec[0] + matrix[2][1] * vec[1] + matrix[2][2] * vec[2],
    ]
}

/// Multiply two 3x3 matrices
pub fn multiply_matrices(a: &Matrix3x3, b: &Matrix3x3) -> Matrix3x3 {
    let mut result: Matrix3x3 = [[0.0; 3]; 3];

    for i in 0..3 {
        for j in 0..3 {
            result[i][j] = a[i][0] * b[0][j] + a[i][1] * b[1][j] + a[i][2] * b[2][j];
        }
    }

    result
}

/// Create rotation matrix around X axis
pub fn rotation_x(angle: f64) -> Matrix3x3 {
    let cos = angle.cos();
    let sin = angle.sin();
    [
        [1.0, 0.0, 0.0],
        [0.0, cos, -sin],
        [0.0, sin, cos],
    ]
}

/// Create rotation matrix around Y axis
pub fn rotation_y(angle: f64) -> Matrix3x3 {
    let cos = angle.cos();
    let sin = angle.sin();
    [
        [cos, 0.0, sin],
        [0.0, 1.0, 0.0],
        [-sin, 0.0, cos],
    ]
}

/// Create rotation matrix around Z axis
pub fn rotation_z(angle: f64) -> Matrix3x3 {
    let cos = angle.cos();
    let sin = angle.sin();
    [
        [cos, -sin, 0.0],
        [sin, cos, 0.0],
        [0.0, 0.0, 1.0],
    ]
}

/// Combine X, Y, Z rotations into a single transformation matrix
pub fn combined_rotation(angle_x: f64, angle_y: f64, angle_z: f64) -> Matrix3x3 {
    let rx = rotation_x(angle_x);
    let ry = rotation_y(angle_y);
    let rz = rotation_z(angle_z);

    // Apply rotations: first X, then Y, then Z
    multiply_matrices(&rz, &multiply_matrices(&ry, &rx))
}
