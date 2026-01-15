# 🎲 Cube

A CLI tool that renders a beautiful 3D wireframe cube rotating across all three axes directly in your terminal.

![Cube Animation](https://via.placeholder.com/600x300/1a1a2e/16213e?text=3D+Rotating+Cube)

## Features

- 🎯 **Smooth Animation** - 30-60 FPS rendering with double buffering
- 🔄 **Multi-axis Rotation** - Simultaneous X, Y, and Z axis rotation
- 🎨 **Color Support** - Multiple ANSI colors to choose from
- 📐 **Perspective Projection** - True 3D to 2D perspective rendering
- ⚡ **Zero Runtime Dependencies** - Pure Rust implementation
- 🖥️ **Terminal Adaptive** - Auto-detects and adapts to terminal size
- 🦀 **Cross-platform** - Works on macOS, Linux, and Windows

## Installation

### From source

Make sure you have [Rust](https://rustup.rs/) installed:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Then build and install:

```bash
# Clone or download the project
cd cube

# Build release version
cargo build --release

# Run directly
cargo run --release

# Or install globally
cargo install --path .
```

## Usage

```bash
cube [OPTIONS]
```

### Options

| Flag | Alias | Description | Default |
|------|-------|-------------|---------|
| `--speed` | `-s` | Rotation speed multiplier | `1.0` |
| `--size` | `-z` | Cube size multiplier | `1.0` |
| `--fps` | `-f` | Target frames per second | `30` |
| `--color` | `-c` | Edge color | `cyan` |
| `--char` | | Rendering character | `█` |
| `--ascii` | `-a` | ASCII art mode with directional chars | `false` |
| `--help` | `-h` | Show help message | |
| `--version` | `-v` | Show version | |

### Available Colors

- `white`, `red`, `green`, `yellow`, `blue`, `magenta`, `cyan`
- Bright variants: `bright_white`, `bright_red`, `bright_green`, `bright_yellow`, `bright_blue`, `bright_magenta`, `bright_cyan`

### Examples

```bash
# Default animation
cargo run --release

# Faster rotation with larger cube
cargo run --release -- -s 2.0 -z 1.5

# Slow magenta cube
cargo run --release -- -s 0.5 -c magenta

# High frame rate with custom character
cargo run --release -- -f 60 --char ●

# Retro ASCII art mode
cargo run --release -- --ascii

# Matrix-style ASCII cube
cargo run --release -- -a -c bright_green
```

## Controls

- **Ctrl+C** - Exit the animation gracefully

## How It Works

### 3D Mathematics

The cube is defined by 8 vertices and 12 edges. Each frame:

1. **Rotation** - Apply rotation matrices for X, Y, and Z axes
2. **Projection** - Convert 3D coordinates to 2D using perspective projection
3. **Rasterization** - Draw lines using Bresenham's algorithm
4. **Rendering** - Output to terminal using ANSI escape sequences

### Rotation Matrices

The cube rotates using standard 3D rotation matrices applied in sequence (X → Y → Z).

### Perspective Projection

Points are projected using: `x' = x * fov / (z + distance)`

This creates a realistic depth effect where objects further from the camera appear smaller.

## Project Structure

```
cube/
├── src/
│   ├── main.rs           # CLI entry point
│   ├── animation.rs      # Animation loop controller
│   ├── cube.rs           # Cube geometry definitions
│   ├── math.rs           # 3D math utilities
│   ├── projection.rs     # 3D to 2D projection
│   └── renderer.rs       # Terminal rendering
├── Cargo.toml
├── README.md
└── PRD.md
```

## Development

```bash
# Run in debug mode
cargo run

# Run with hot reload (requires cargo-watch)
cargo watch -x run

# Run tests
cargo test

# Check for issues
cargo clippy
```

## License

MIT
