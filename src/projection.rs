//! 3D to 2D projection utilities

use crate::math::Vec3;

/// 2D point for screen coordinates
#[derive(Clone, Copy)]
pub struct Point2D {
    pub x: f64,
    pub y: f64,
}

/// Projection configuration
pub struct ProjectionConfig {
    pub fov: f64,          // Field of view multiplier
    pub distance: f64,     // Camera distance from origin
    pub aspect_ratio: f64, // Terminal character aspect ratio (height/width)
}

impl Default for ProjectionConfig {
    fn default() -> Self {
        Self {
            fov: 1.0,
            distance: 4.0,
            aspect_ratio: 2.0, // Terminal chars are roughly 2x taller than wide
        }
    }
}

/// Project a 3D point to 2D screen coordinates using perspective projection
pub fn project_3d_to_2d(point: &Vec3, config: &ProjectionConfig) -> Point2D {
    let [x, y, z] = *point;

    // Perspective division
    let scale = config.fov / (z + config.distance);

    Point2D {
        x: x * scale * config.aspect_ratio, // Correct for terminal aspect ratio
        y: y * scale,
    }
}

/// Convert normalized coordinates (-1 to 1) to screen coordinates
pub fn to_screen_coords(point: &Point2D, width: u16, height: u16, scale: f64) -> Point2D {
    let center_x = width as f64 / 2.0;
    let center_y = height as f64 / 2.0;

    // Scale determines how much of the screen the cube fills
    let screen_scale = (width.min(height) as f64) * 0.3 * scale;

    Point2D {
        x: (center_x + point.x * screen_scale).round(),
        y: (center_y - point.y * screen_scale).round(), // Invert Y for screen coords
    }
}
