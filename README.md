# Korogari (転がり)

A terminal parking puzzle game inspired by *Rush Hour* / *Unblock Me*, built with Rust and [Ratatui](https://ratatui.rs).

Slide vehicles out of the way to free the target car and guide it to the exit.

```
╦╔═╔═╗╦═╗╔═╗╔═╗╔═╗╦═╗╦
╠╩╗║ ║╠╦╝║ ║║ ╦╠═╣╠╦╝║
╩ ╩╚═╝╩╚═╚═╝╚═╝╩ ╩╩╚═╩
  ころがり — A parking puzzle
```

## How to play

1. Move the cursor with **arrow keys** or **hjkl**
2. Press **Space** or **Enter** to select the vehicle under the cursor
3. Use **arrow keys** / **hjkl** to slide the selected vehicle along its axis (one cell per press)
4. Press **Esc** to deselect
5. Free the **red target car** (marked with `★`) so it can reach the **exit** on the board edge

A "move" counts each time you slide a vehicle, regardless of how many cells.

## Install & run

```sh
# Clone and build
git clone https://github.com/YannickHerrero/Korogari.git
cd Korogari
cargo run --release
```

Requires Rust 1.70+ (edition 2021).

## Controls

| Key | Action |
|-----|--------|
| `hjkl` / arrows | Move cursor (or slide selected vehicle) |
| `Space` / `Enter` | Select / deselect vehicle |
| `r` | Reset level |
| `Esc` | Deselect vehicle / back to menu |
| `q` | Quit (from home screen) |

## Levels

6 built-in levels of increasing difficulty:

| Level | Vehicles | Difficulty |
|-------|----------|------------|
| 1 | 1 | Tutorial |
| 2 | 2 | Easy |
| 3 | 3 | Easy+ |
| 4 | 5 | Intermediate |
| 5 | 6 | Intermediate+ (trucks) |
| 6 | 7 | Hard |

## Project structure

```
src/
├── main.rs           # Terminal setup, event loop, screen drawing, input
├── app.rs            # App state, screen transitions, level definitions
├── event.rs          # Crossterm event polling
├── game/
│   ├── board.rs      # Board: occupancy grid, movement, victory detection
│   └── vehicle.rs    # Vehicle, orientation, movement directions
└── ui/
    ├── theme.rs      # Color palette, cell dimensions
    └── widgets.rs    # BoardWidget renderer
```

## Tech stack

- [Ratatui](https://ratatui.rs) + [Crossterm](https://github.com/crossterm-rs/crossterm) for terminal UI
- [serde](https://serde.rs) for level serialization (planned)
- [anyhow](https://github.com/dtolnay/anyhow) for error handling

## License

MIT
