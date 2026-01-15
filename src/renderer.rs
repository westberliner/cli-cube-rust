//! Terminal rendering and buffer management

use crate::projection::Point2D;
use crossterm::{
    cursor::{Hide, MoveTo, Show},
    execute,
    style::{Color, Print, ResetColor, SetForegroundColor},
    terminal::{self, Clear, ClearType},
};
use std::io::{stdout, Write};

/// ASCII art character sets
pub struct AsciiChars;

impl AsciiChars {
    pub const HORIZONTAL: char = '-';
    pub const VERTICAL: char = '|';
    pub const DIAGONAL1: char = '/';
    pub const DIAGONAL2: char = '\\';
    pub const CORNER: char = '+';
}

/// Parse color name to crossterm Color
pub fn parse_color(name: &str) -> Color {
    match name.to_lowercase().as_str() {
        "white" => Color::White,
        "red" => Color::Red,
        "green" => Color::Green,
        "yellow" => Color::Yellow,
        "blue" => Color::Blue,
        "magenta" => Color::Magenta,
        "cyan" => Color::Cyan,
        "bright_white" => Color::White,
        "bright_red" => Color::Red,
        "bright_green" => Color::Green,
        "bright_yellow" => Color::Yellow,
        "bright_blue" => Color::Blue,
        "bright_magenta" => Color::Magenta,
        "bright_cyan" => Color::Cyan,
        _ => Color::Cyan,
    }
}

/// Screen buffer for double-buffering
pub struct ScreenBuffer {
    buffer: Vec<Vec<char>>,
    width: u16,
    height: u16,
    char: char,
    color: Color,
    ascii_mode: bool,
}

impl ScreenBuffer {
    pub fn new(width: u16, height: u16, ch: char, color: Color, ascii_mode: bool) -> Self {
        let buffer = vec![vec![' '; width as usize]; height as usize];
        Self {
            buffer,
            width,
            height,
            char: ch,
            color,
            ascii_mode,
        }
    }

    /// Clear the buffer
    pub fn clear(&mut self) {
        for row in &mut self.buffer {
            for cell in row {
                *cell = ' ';
            }
        }
    }

    /// Set a pixel at the given coordinates
    fn set_pixel(&mut self, x: i32, y: i32) {
        if x >= 0 && x < self.width as i32 && y >= 0 && y < self.height as i32 {
            self.buffer[y as usize][x as usize] = self.char;
        }
    }

    /// Get ASCII character based on line direction
    fn get_ascii_char(&self, dx: i32, dy: i32) -> char {
        if !self.ascii_mode {
            return self.char;
        }

        let abs_dx = dx.abs();
        let abs_dy = dy.abs();

        // Determine line direction and pick appropriate character
        if (abs_dy as f64) < (abs_dx as f64) * 0.3 {
            // Mostly horizontal
            AsciiChars::HORIZONTAL
        } else if (abs_dx as f64) < (abs_dy as f64) * 0.3 {
            // Mostly vertical
            AsciiChars::VERTICAL
        } else if (dx > 0 && dy > 0) || (dx < 0 && dy < 0) {
            // Diagonal: top-left to bottom-right
            AsciiChars::DIAGONAL2
        } else {
            // Diagonal: top-right to bottom-left
            AsciiChars::DIAGONAL1
        }
    }

    /// Set a pixel with a specific character (for ASCII mode)
    fn set_pixel_char(&mut self, x: i32, y: i32, ch: char) {
        if x >= 0 && x < self.width as i32 && y >= 0 && y < self.height as i32 {
            let current = self.buffer[y as usize][x as usize];
            // In ASCII mode, corners/intersections get special treatment
            if self.ascii_mode && current != ' ' {
                self.buffer[y as usize][x as usize] = AsciiChars::CORNER;
            } else {
                self.buffer[y as usize][x as usize] = ch;
            }
        }
    }

    /// Draw a line between two points using Bresenham's algorithm
    pub fn draw_line(&mut self, p1: &Point2D, p2: &Point2D) {
        let mut x0 = p1.x.round() as i32;
        let mut y0 = p1.y.round() as i32;
        let x1 = p2.x.round() as i32;
        let y1 = p2.y.round() as i32;

        let dx = x1 - x0;
        let dy = y1 - y0;
        let abs_dx = dx.abs();
        let abs_dy = dy.abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = abs_dx - abs_dy;

        // Get the character for this line direction
        let line_char = self.get_ascii_char(dx, dy);

        loop {
            if self.ascii_mode {
                self.set_pixel_char(x0, y0, line_char);
            } else {
                self.set_pixel(x0, y0);
            }

            if x0 == x1 && y0 == y1 {
                break;
            }

            let e2 = 2 * err;
            if e2 > -abs_dy {
                err -= abs_dy;
                x0 += sx;
            }
            if e2 < abs_dx {
                err += abs_dx;
                y0 += sy;
            }
        }
    }

    /// Render the buffer to the terminal
    pub fn render(&self) -> std::io::Result<()> {
        let mut stdout = stdout();

        execute!(stdout, MoveTo(0, 0), SetForegroundColor(self.color))?;

        for row in &self.buffer {
            let line: String = row.iter().collect();
            execute!(stdout, Print(&line), Print("\n"))?;
        }

        execute!(stdout, ResetColor)?;
        stdout.flush()?;

        Ok(())
    }

    /// Update buffer dimensions
    pub fn resize(&mut self, width: u16, height: u16) {
        self.width = width;
        self.height = height;
        self.buffer = vec![vec![' '; width as usize]; height as usize];
    }

    pub fn width(&self) -> u16 {
        self.width
    }

    pub fn height(&self) -> u16 {
        self.height
    }
}

/// Get terminal dimensions
pub fn get_terminal_size() -> (u16, u16) {
    terminal::size().unwrap_or((80, 24))
}

/// Initialize the terminal for animation
pub fn init_terminal() -> std::io::Result<()> {
    let mut stdout = stdout();
    execute!(stdout, Hide, Clear(ClearType::All))?;
    Ok(())
}

/// Restore the terminal to normal state
pub fn restore_terminal() -> std::io::Result<()> {
    let mut stdout = stdout();
    execute!(stdout, Clear(ClearType::All), MoveTo(0, 0), Show, ResetColor)?;
    Ok(())
}
