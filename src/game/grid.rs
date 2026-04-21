use super::tile::{Direction, Tile};

/// The puzzle grid.
pub struct Grid {
    pub width: usize,
    pub height: usize,
    /// Row-major storage. `None` = empty cell.
    pub cells: Vec<Option<Tile>>,
    /// Position of the empty cell (col, row).
    pub empty: (usize, usize),
    /// Current cursor position (col, row).
    pub cursor: (usize, usize),
}

impl Grid {
    pub fn new(width: usize, height: usize, empty: (usize, usize)) -> Self {
        let cells = vec![None; width * height];
        Self {
            width,
            height,
            cells,
            empty,
            cursor: (0, 0),
        }
    }

    /// Get a reference to the tile at (col, row).
    pub fn get(&self, col: usize, row: usize) -> Option<&Tile> {
        if col < self.width && row < self.height {
            self.cells[row * self.width + col].as_ref()
        } else {
            None
        }
    }

    /// Set a tile at (col, row).
    pub fn set(&mut self, col: usize, row: usize, tile: Tile) {
        if col < self.width && row < self.height {
            self.cells[row * self.width + col] = Some(tile);
        }
    }

    /// Check if (col, row) is within bounds.
    pub fn in_bounds(&self, col: i32, row: i32) -> bool {
        col >= 0 && row >= 0 && (col as usize) < self.width && (row as usize) < self.height
    }

    /// Move cursor in the given direction.
    pub fn move_cursor(&mut self, dir: Direction) {
        let (dc, dr) = dir.delta();
        let new_col = self.cursor.0 as i32 + dc;
        let new_row = self.cursor.1 as i32 + dr;
        if self.in_bounds(new_col, new_row) {
            self.cursor = (new_col as usize, new_row as usize);
        }
    }

    /// Try to slide the tile at the cursor position into the empty cell.
    /// Returns true if the slide happened.
    pub fn try_slide_at_cursor(&mut self) -> bool {
        let (cx, cy) = self.cursor;
        let (ex, ey) = self.empty;

        // The cursor must be adjacent to the empty cell
        let dx = (cx as i32 - ex as i32).abs();
        let dy = (cy as i32 - ey as i32).abs();
        if (dx + dy) != 1 {
            return false;
        }

        // The tile must be movable
        let idx_cursor = cy * self.width + cx;
        let idx_empty = ey * self.width + ex;

        let is_movable = self.cells[idx_cursor]
            .as_ref()
            .is_some_and(|t| t.movable);

        if !is_movable {
            return false;
        }

        // Swap: move tile to empty, leave cursor cell empty
        self.cells.swap(idx_cursor, idx_empty);
        self.empty = (cx, cy);
        true
    }

    /// Move the empty cell in the given direction, pulling the tile from
    /// the opposite side (vacuum mode). Returns true if the move happened.
    pub fn try_move_empty(&mut self, dir: Direction) -> bool {
        let (dc, dr) = dir.delta();
        let new_col = self.empty.0 as i32 + dc;
        let new_row = self.empty.1 as i32 + dr;

        if !self.in_bounds(new_col, new_row) {
            return false;
        }

        let nc = new_col as usize;
        let nr = new_row as usize;

        let idx_new = nr * self.width + nc;
        let is_movable = self.cells[idx_new].as_ref().is_some_and(|t| t.movable);

        if !is_movable {
            return false;
        }

        let idx_empty = self.empty.1 * self.width + self.empty.0;
        self.cells.swap(idx_empty, idx_new);
        self.empty = (nc, nr);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::tile::TileKind;

    fn make_test_grid() -> Grid {
        // 3x3 grid, empty at (2,2)
        let mut grid = Grid::new(3, 3, (2, 2));
        // Fill all cells except (2,2) with movable straight pipes
        for row in 0..3 {
            for col in 0..3 {
                if (col, row) != (2, 2) {
                    grid.set(
                        col,
                        row,
                        Tile::new(TileKind::Straight, &[Direction::E, Direction::W], true),
                    );
                }
            }
        }
        grid
    }

    #[test]
    fn cursor_movement_stays_in_bounds() {
        let mut grid = make_test_grid();
        grid.cursor = (0, 0);
        grid.move_cursor(Direction::N);
        assert_eq!(grid.cursor, (0, 0));
        grid.move_cursor(Direction::W);
        assert_eq!(grid.cursor, (0, 0));
        grid.move_cursor(Direction::S);
        assert_eq!(grid.cursor, (0, 1));
        grid.move_cursor(Direction::E);
        assert_eq!(grid.cursor, (1, 1));
    }

    #[test]
    fn slide_adjacent_to_empty() {
        let mut grid = make_test_grid();
        // empty at (2,2), cursor at (1,2) should slide
        grid.cursor = (1, 2);
        assert!(grid.try_slide_at_cursor());
        assert_eq!(grid.empty, (1, 2));
        assert!(grid.get(2, 2).is_some());
    }

    #[test]
    fn slide_not_adjacent_fails() {
        let mut grid = make_test_grid();
        grid.cursor = (0, 0);
        assert!(!grid.try_slide_at_cursor());
    }

    #[test]
    fn slide_fixed_tile_fails() {
        let mut grid = make_test_grid();
        // Place a fixed tile at (1,2)
        grid.set(
            1,
            2,
            Tile::new(TileKind::Entry, &[Direction::E], false),
        );
        grid.cursor = (1, 2);
        assert!(!grid.try_slide_at_cursor());
    }

    #[test]
    fn move_empty_vacuum() {
        let mut grid = make_test_grid();
        // empty at (2,2), move empty West -> pulls tile from (1,2)
        assert!(grid.try_move_empty(Direction::W));
        assert_eq!(grid.empty, (1, 2));
    }
}
