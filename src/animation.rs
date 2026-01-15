//! Animation loop and timing

use crate::cube::{scale_vertices, EDGES, VERTICES};
use crate::math::{combined_rotation, multiply_matrix_vector, Vec3};
use crate::projection::{project_3d_to_2d, to_screen_coords, ProjectionConfig};
use crate::renderer::{get_terminal_size, init_terminal, restore_terminal, parse_color, ScreenBuffer};
use crossterm::style::Color;
use std::time::{Duration, Instant};

/// Animation configuration
#[derive(Clone)]
pub struct AnimationConfig {
    pub speed: f64,      // Rotation speed multiplier
    pub size: f64,       // Cube size multiplier
    pub fps: u32,        // Target frames per second
    pub color: String,   // Edge color
    pub char: char,      // Render character
    pub ascii: bool,     // ASCII art mode
}

impl Default for AnimationConfig {
    fn default() -> Self {
        Self {
            speed: 1.0,
            size: 1.0,
            fps: 30,
            color: "cyan".to_string(),
            char: '█',
            ascii: false,
        }
    }
}

/// Main animation controller
pub struct CubeAnimation {
    config: AnimationConfig,
    buffer: ScreenBuffer,
    running: bool,
    angle_x: f64,
    angle_y: f64,
    angle_z: f64,
    projection_config: ProjectionConfig,
}

impl CubeAnimation {
    pub fn new(config: AnimationConfig) -> Self {
        let (width, height) = get_terminal_size();
        
        let color: Color = if config.ascii {
            Color::Green
        } else {
            parse_color(&config.color)
        };
        
        let ch = if config.ascii { '+' } else { config.char };

        let buffer = ScreenBuffer::new(width, height, ch, color, config.ascii);

        Self {
            config,
            buffer,
            running: false,
            angle_x: 0.0,
            angle_y: 0.0,
            angle_z: 0.0,
            projection_config: ProjectionConfig::default(),
        }
    }

    /// Start the animation loop
    pub fn start(&mut self) -> std::io::Result<()> {
        self.running = true;
        init_terminal()?;
        self.run_loop()
    }

    /// Stop the animation
    pub fn stop(&mut self) -> std::io::Result<()> {
        self.running = false;
        restore_terminal()
    }

    /// Main animation loop
    fn run_loop(&mut self) -> std::io::Result<()> {
        let frame_duration = Duration::from_secs_f64(1.0 / self.config.fps as f64);

        while self.running {
            let start_time = Instant::now();

            // Check for terminal resize
            let (new_width, new_height) = get_terminal_size();
            if new_width != self.buffer.width() || new_height != self.buffer.height() {
                self.buffer.resize(new_width, new_height);
            }

            self.update();
            self.render()?;

            let elapsed = start_time.elapsed();
            if elapsed < frame_duration {
                std::thread::sleep(frame_duration - elapsed);
            }
        }

        Ok(())
    }

    /// Update rotation angles
    fn update(&mut self) {
        let speed = self.config.speed * 0.02;

        // Different rotation speeds for each axis for interesting motion
        self.angle_x += speed * 1.0;
        self.angle_y += speed * 0.7;
        self.angle_z += speed * 0.5;
    }

    /// Render the current frame
    fn render(&mut self) -> std::io::Result<()> {
        self.buffer.clear();

        // Get the combined rotation matrix
        let rotation_matrix = combined_rotation(self.angle_x, self.angle_y, self.angle_z);

        // Scale vertices
        let scaled_vertices = scale_vertices(&VERTICES, self.config.size);

        // Transform all vertices
        let transformed_vertices: Vec<Vec3> = scaled_vertices
            .iter()
            .map(|vertex| multiply_matrix_vector(&rotation_matrix, vertex))
            .collect();

        // Project vertices to 2D
        let projected_vertices: Vec<_> = transformed_vertices
            .iter()
            .map(|vertex| project_3d_to_2d(vertex, &self.projection_config))
            .collect();

        // Convert to screen coordinates
        let screen_vertices: Vec<_> = projected_vertices
            .iter()
            .map(|point| {
                to_screen_coords(
                    point,
                    self.buffer.width(),
                    self.buffer.height(),
                    self.config.size,
                )
            })
            .collect();

        // Draw all edges
        for (i, j) in EDGES.iter() {
            self.buffer.draw_line(&screen_vertices[*i], &screen_vertices[*j]);
        }

        // Output the frame
        self.buffer.render()
    }
}
