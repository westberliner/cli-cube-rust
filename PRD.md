# Product Requirements Document: 3D Rotating Cube CLI

## Overview

A command-line interface (CLI) tool built with Bun that renders and animates a 3D wireframe cube rotating continuously across all three axes (X, Y, Z) directly in the terminal. The animation leverages ANSI escape codes for smooth rendering in zsh and other terminal emulators.

---

## Goals & Objectives

### Primary Goals
- Create a visually appealing 3D cube animation that runs entirely in the terminal
- Demonstrate smooth rotation across X, Y, and Z axes simultaneously
- Provide a performant, low-resource animation using Bun's runtime

### Secondary Goals
- Offer customization options for users (speed, size, character style)
- Support graceful exit handling (Ctrl+C)
- Maintain cross-platform terminal compatibility

---

## Features & Requirements

### Core Features

| Feature | Priority | Description |
|---------|----------|-------------|
| 3D Cube Rendering | P0 | Render a wireframe cube using ASCII/Unicode characters |
| Multi-axis Rotation | P0 | Continuous rotation around X, Y, and Z axes |
| Smooth Animation | P0 | 60fps target with ANSI escape sequences for flicker-free updates |
| Terminal Adaptation | P1 | Auto-detect terminal size and center the cube |
| Graceful Exit | P1 | Clean terminal restoration on Ctrl+C or exit |

### Optional Features

| Feature | Priority | Description |
|---------|----------|-------------|
| Custom Rotation Speed | P2 | CLI flag to adjust rotation velocity |
| Custom Cube Size | P2 | CLI flag to scale the cube dimensions |
| Color Support | P2 | ANSI color codes for edges/vertices |
| Character Style | P3 | Choose between ASCII (`+`, `-`, `|`) or Unicode box-drawing characters |
| Perspective Projection | P2 | Adjustable camera distance for depth effect |

---

## Technical Specifications

### Technology Stack

- **Runtime**: Bun (latest stable)
- **Language**: TypeScript
- **Dependencies**: Minimal (prefer zero external dependencies)
- **Target Shell**: zsh (with bash/fish compatibility)

### 3D Math Requirements

#### Coordinate System
- Right-handed coordinate system
- Origin at center of terminal viewport
- Z-axis pointing out of screen (toward viewer)

#### Rotation Matrices

**X-axis rotation:**
```
| 1    0        0    |
| 0    cos(θ)  -sin(θ) |
| 0    sin(θ)   cos(θ) |
```

**Y-axis rotation:**
```
| cos(θ)   0   sin(θ) |
| 0        1   0      |
| -sin(θ)  0   cos(θ) |
```

**Z-axis rotation:**
```
| cos(θ)  -sin(θ)  0 |
| sin(θ)   cos(θ)  0 |
| 0        0       1 |
```

#### Projection
- Perspective projection from 3D to 2D terminal coordinates
- Projection formula: `x' = x * fov / (z + distance)`, `y' = y * fov / (z + distance)`
- Aspect ratio correction for terminal character dimensions (typically 2:1 height:width)

### Cube Definition

8 vertices defined in normalized coordinates (-1 to 1):
```typescript
const vertices = [
  [-1, -1, -1], // 0: back-bottom-left
  [ 1, -1, -1], // 1: back-bottom-right
  [ 1,  1, -1], // 2: back-top-right
  [-1,  1, -1], // 3: back-top-left
  [-1, -1,  1], // 4: front-bottom-left
  [ 1, -1,  1], // 5: front-bottom-right
  [ 1,  1,  1], // 6: front-top-right
  [-1,  1,  1], // 7: front-top-left
];
```

12 edges connecting vertices:
```typescript
const edges = [
  [0, 1], [1, 2], [2, 3], [3, 0], // back face
  [4, 5], [5, 6], [6, 7], [7, 4], // front face
  [0, 4], [1, 5], [2, 6], [3, 7], // connecting edges
];
```

### Rendering Pipeline

1. **Transform**: Apply rotation matrices to all vertices
2. **Project**: Convert 3D coordinates to 2D screen space
3. **Rasterize**: Draw lines between projected edge endpoints using Bresenham's algorithm
4. **Buffer**: Write to off-screen character buffer
5. **Display**: Output buffer to terminal with ANSI cursor positioning

### ANSI Escape Sequences

| Sequence | Purpose |
|----------|---------|
| `\x1b[2J` | Clear entire screen |
| `\x1b[H` | Move cursor to home (0,0) |
| `\x1b[?25l` | Hide cursor |
| `\x1b[?25h` | Show cursor |
| `\x1b[{row};{col}H` | Position cursor |

### Performance Targets

- **Frame Rate**: 30-60 FPS (configurable)
- **CPU Usage**: < 5% on modern hardware
- **Memory**: < 50MB RSS
- **Startup Time**: < 100ms

---

## CLI Interface

### Usage

```bash
cube [options]
```

### Options

| Flag | Alias | Type | Default | Description |
|------|-------|------|---------|-------------|
| `--speed` | `-s` | number | 1.0 | Rotation speed multiplier |
| `--size` | `-z` | number | 1.0 | Cube size multiplier |
| `--fps` | `-f` | number | 30 | Target frames per second |
| `--color` | `-c` | string | white | Edge color (white, red, green, blue, cyan, magenta, yellow) |
| `--char` | | string | * | Character used for rendering |
| `--help` | `-h` | boolean | | Show help message |
| `--version` | `-v` | boolean | | Show version |

### Examples

```bash
# Default animation
cube

# Faster rotation with larger cube
cube --speed 2.0 --size 1.5

# Colorful slow rotation
cube -s 0.5 -c cyan

# High frame rate with custom character
cube --fps 60 --char █
```

---

## File Structure

```
cube/
├── src/
│   ├── index.ts          # Entry point, CLI argument parsing
│   ├── cube.ts           # Cube geometry and vertex definitions
│   ├── math.ts           # 3D math utilities (matrices, vectors)
│   ├── renderer.ts       # Terminal rendering and buffer management
│   ├── projection.ts     # 3D to 2D projection logic
│   └── animation.ts      # Animation loop and timing
├── package.json
├── tsconfig.json
├── bunfig.toml
├── README.md
└── PRD.md
```

---

## User Experience

### Startup Behavior
1. Parse CLI arguments
2. Detect terminal dimensions
3. Hide cursor
4. Clear screen
5. Begin animation immediately

### Runtime Behavior
- Cube rotates smoothly and continuously
- Animation adapts if terminal is resized
- No user interaction required during animation

### Exit Behavior
1. Capture SIGINT (Ctrl+C) and SIGTERM
2. Stop animation loop
3. Clear screen
4. Restore cursor visibility
5. Exit with code 0

---

## Success Criteria

### Functional Requirements
- [ ] Cube renders correctly with all 12 edges visible
- [ ] Rotation occurs simultaneously on X, Y, and Z axes
- [ ] Animation runs without visible flickering
- [ ] Terminal state is properly restored on exit
- [ ] All CLI flags work as documented

### Performance Requirements
- [ ] Maintains target FPS consistently
- [ ] No memory leaks during extended runtime
- [ ] Startup time under 100ms

### Quality Requirements
- [ ] Zero runtime dependencies
- [ ] TypeScript strict mode enabled
- [ ] Works on macOS, Linux terminals
- [ ] Compatible with zsh, bash, and fish shells

---

## Implementation Phases

### Phase 1: Core (MVP)
- Basic cube geometry
- Single-axis rotation
- Simple ASCII rendering
- Hardcoded parameters

### Phase 2: Full Rotation
- Multi-axis rotation matrices
- Perspective projection
- Bresenham line drawing
- Double buffering

### Phase 3: Polish
- CLI argument parsing
- Color support
- Terminal resize handling
- Graceful exit handling

### Phase 4: Optimization
- Performance profiling
- Frame timing optimization
- Memory optimization

---

## References

- [ANSI Escape Codes](https://en.wikipedia.org/wiki/ANSI_escape_code)
- [3D Projection](https://en.wikipedia.org/wiki/3D_projection)
- [Rotation Matrix](https://en.wikipedia.org/wiki/Rotation_matrix)
- [Bresenham's Line Algorithm](https://en.wikipedia.org/wiki/Bresenham%27s_line_algorithm)
- [Bun Documentation](https://bun.sh/docs)

