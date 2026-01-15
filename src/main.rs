//! 3D Rotating Cube CLI
//! A terminal animation of a wireframe cube rotating on all axes

mod animation;
mod cube;
mod math;
mod projection;
mod renderer;

use animation::{AnimationConfig, CubeAnimation};
use clap::Parser;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

const BANNER: &str = r#"
  ██████╗██╗   ██╗██████╗ ███████╗
 ██╔════╝██║   ██║██╔══██╗██╔════╝
 ██║     ██║   ██║██████╔╝█████╗  
 ██║     ██║   ██║██╔══██╗██╔══╝  
 ╚██████╗╚██████╔╝██████╔╝███████╗
  ╚═════╝ ╚═════╝ ╚═════╝ ╚══════╝
"#;

const AVAILABLE_COLORS: &[&str] = &[
    "white", "red", "green", "yellow", "blue", "magenta", "cyan",
    "bright_white", "bright_red", "bright_green", "bright_yellow",
    "bright_blue", "bright_magenta", "bright_cyan",
];

/// A 3D rotating cube animation for your terminal
#[derive(Parser)]
#[command(name = "cube")]
#[command(version = "1.0.0")]
#[command(about = "A 3D rotating cube animation for your terminal", long_about = None)]
#[command(before_help = BANNER)]
struct Cli {
    /// Rotation speed multiplier
    #[arg(short = 's', long, default_value = "1.0")]
    speed: f64,

    /// Cube size multiplier
    #[arg(short = 'z', long, default_value = "1.0")]
    size: f64,

    /// Target frames per second
    #[arg(short = 'f', long, default_value = "30")]
    fps: u32,

    /// Edge color (white, red, green, yellow, blue, magenta, cyan, or bright_* variants)
    #[arg(short = 'c', long, default_value = "cyan")]
    color: String,

    /// Character used for rendering
    #[arg(long, default_value = "█")]
    char: char,

    /// ASCII art mode with directional characters (+ - | / \)
    #[arg(short = 'a', long)]
    ascii: bool,
}

fn validate_args(cli: &Cli) -> Result<(), String> {
    if cli.speed <= 0.0 {
        return Err("Speed must be a positive number".to_string());
    }

    if cli.size <= 0.0 {
        return Err("Size must be a positive number".to_string());
    }

    if cli.fps < 1 || cli.fps > 120 {
        return Err("FPS must be between 1 and 120".to_string());
    }

    if !AVAILABLE_COLORS.contains(&cli.color.to_lowercase().as_str()) {
        return Err(format!(
            "Unknown color: {}. Available colors: {}",
            cli.color,
            AVAILABLE_COLORS.join(", ")
        ));
    }

    Ok(())
}

fn main() {
    let cli = Cli::parse();

    if let Err(e) = validate_args(&cli) {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }

    let config = AnimationConfig {
        speed: cli.speed,
        size: cli.size,
        fps: cli.fps,
        color: cli.color,
        char: cli.char,
        ascii: cli.ascii,
    };

    let mut animation = CubeAnimation::new(config);

    // Set up signal handler for graceful shutdown
    let running = Arc::new(AtomicBool::new(true));
    let r = running.clone();

    ctrlc::set_handler(move || {
        r.store(false, Ordering::SeqCst);
    })
    .expect("Error setting Ctrl-C handler");

    // Start the animation in a way that can be interrupted
    std::thread::spawn(move || {
        if let Err(e) = animation.start() {
            eprintln!("Animation error: {}", e);
        }
    });

    // Wait for Ctrl+C
    while running.load(Ordering::SeqCst) {
        std::thread::sleep(std::time::Duration::from_millis(100));
    }

    // Restore terminal
    if let Err(e) = renderer::restore_terminal() {
        eprintln!("Error restoring terminal: {}", e);
    }
}
