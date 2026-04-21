use serde::Deserialize;

/// Cardinal directions: N=0, E=1, S=2, W=3.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
pub enum Direction {
    N,
    E,
    S,
    W,
}

impl Direction {
    /// The opposite direction.
    pub fn opposite(self) -> Self {
        match self {
            Direction::N => Direction::S,
            Direction::E => Direction::W,
            Direction::S => Direction::N,
            Direction::W => Direction::E,
        }
    }

    /// Index into the connections array (N=0, E=1, S=2, W=3).
    pub fn index(self) -> usize {
        match self {
            Direction::N => 0,
            Direction::E => 1,
            Direction::S => 2,
            Direction::W => 3,
        }
    }

    /// Offset to apply to (col, row) when moving in this direction.
    pub fn delta(self) -> (i32, i32) {
        match self {
            Direction::N => (0, -1),
            Direction::E => (1, 0),
            Direction::S => (0, 1),
            Direction::W => (-1, 0),
        }
    }
}

/// The kind of tile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TileKind {
    /// Starting point of the path.
    Entry,
    /// Ending point of the path.
    Exit,
    /// A straight pipe segment (horizontal or vertical).
    Straight,
    /// A 90-degree bend.
    Bend,
}

/// A single tile on the grid.
#[derive(Debug, Clone)]
pub struct Tile {
    /// Which directions this tile connects to. [N, E, S, W]
    pub connections: [bool; 4],
    /// What kind of tile this is.
    pub kind: TileKind,
    /// Whether the player can slide this tile.
    pub movable: bool,
}

impl Tile {
    pub fn new(kind: TileKind, connections: &[Direction], movable: bool) -> Self {
        let mut conns = [false; 4];
        for &dir in connections {
            conns[dir.index()] = true;
        }
        Self {
            connections: conns,
            kind,
            movable,
        }
    }

    /// Check if this tile connects in the given direction.
    pub fn connects(&self, dir: Direction) -> bool {
        self.connections[dir.index()]
    }

    /// Unicode box-drawing character(s) for this tile's pipe shape.
    pub fn pipe_char(&self) -> &'static str {
        let [n, e, s, w] = self.connections;
        match (n, e, s, w) {
            // Straight
            (true, false, true, false) => "┃",
            (false, true, false, true) => "━",
            // Bends
            (true, true, false, false) => "┗",
            (true, false, false, true) => "┛",
            (false, true, true, false) => "┏",
            (false, false, true, true) => "┓",
            // Single-direction (entry/exit stubs)
            (true, false, false, false) => "╹",
            (false, true, false, false) => "╺",
            (false, false, true, false) => "╻",
            (false, false, false, true) => "╸",
            // Fallback
            _ => "?",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn direction_opposite() {
        assert_eq!(Direction::N.opposite(), Direction::S);
        assert_eq!(Direction::E.opposite(), Direction::W);
    }

    #[test]
    fn tile_connections() {
        let tile = Tile::new(TileKind::Straight, &[Direction::E, Direction::W], true);
        assert!(tile.connects(Direction::E));
        assert!(tile.connects(Direction::W));
        assert!(!tile.connects(Direction::N));
        assert!(!tile.connects(Direction::S));
    }

    #[test]
    fn pipe_chars() {
        let straight_h = Tile::new(TileKind::Straight, &[Direction::E, Direction::W], true);
        assert_eq!(straight_h.pipe_char(), "━");

        let bend = Tile::new(TileKind::Bend, &[Direction::N, Direction::E], true);
        assert_eq!(bend.pipe_char(), "┗");
    }
}
