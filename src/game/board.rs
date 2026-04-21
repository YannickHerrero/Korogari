use super::vehicle::{MoveDir, Orientation, Vehicle};
use serde::Deserialize;

/// Which side of the board the exit is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ExitSide {
    Right,
    Left,
    Top,
    Bottom,
}

/// The exit position on the board edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Exit {
    pub side: ExitSide,
    /// The row (for left/right exits) or column (for top/bottom exits).
    pub pos: u8,
}

/// The parking board.
#[derive(Debug, Clone)]
pub struct Board {
    pub width: u8,
    pub height: u8,
    pub vehicles: Vec<Vehicle>,
    pub exit: Exit,
    /// Cursor position on the grid (col, row).
    pub cursor: (u8, u8),
    /// Index of the currently selected vehicle, if any.
    pub selected: Option<usize>,
}

impl Board {
    pub fn new(width: u8, height: u8, exit: Exit, vehicles: Vec<Vehicle>) -> Self {
        Self {
            width,
            height,
            vehicles,
            exit,
            cursor: (0, 0),
            selected: None,
        }
    }

    /// Build the occupancy grid. Each cell contains `Some(index)` into
    /// `self.vehicles` or `None` if empty.
    pub fn occupancy(&self) -> Vec<Option<usize>> {
        let size = self.width as usize * self.height as usize;
        let mut grid = vec![None; size];
        for (idx, v) in self.vehicles.iter().enumerate() {
            for (c, r) in v.cells() {
                let i = r as usize * self.width as usize + c as usize;
                grid[i] = Some(idx);
            }
        }
        grid
    }

    /// Find the vehicle at the given cell, returning its index.
    pub fn vehicle_at(&self, col: u8, row: u8) -> Option<usize> {
        let i = row as usize * self.width as usize + col as usize;
        self.occupancy()[i]
    }

    /// Check if a vehicle can move one step in the given direction.
    pub fn can_move(&self, vehicle_idx: usize, dir: MoveDir) -> bool {
        let v = &self.vehicles[vehicle_idx];
        let occ = self.occupancy();

        // Determine the cell that would need to be free
        let check = match (v.orientation, dir) {
            (Orientation::Horizontal, MoveDir::Backward) => {
                if v.col == 0 {
                    return false;
                }
                (v.col - 1, v.row)
            }
            (Orientation::Horizontal, MoveDir::Forward) => {
                let tail_col = v.col + v.length - 1;
                if tail_col + 1 >= self.width {
                    return false;
                }
                (tail_col + 1, v.row)
            }
            (Orientation::Vertical, MoveDir::Backward) => {
                if v.row == 0 {
                    return false;
                }
                (v.col, v.row - 1)
            }
            (Orientation::Vertical, MoveDir::Forward) => {
                let tail_row = v.row + v.length - 1;
                if tail_row + 1 >= self.height {
                    return false;
                }
                (v.col, tail_row + 1)
            }
        };

        let i = check.1 as usize * self.width as usize + check.0 as usize;
        occ[i].is_none()
    }

    /// Move a vehicle one step in the given direction.
    /// Returns `true` if the move was legal and applied.
    pub fn try_move(&mut self, vehicle_idx: usize, dir: MoveDir) -> bool {
        if !self.can_move(vehicle_idx, dir) {
            return false;
        }
        self.vehicles[vehicle_idx].apply_move(dir);
        true
    }

    /// Check if the target vehicle has reached the exit.
    pub fn is_solved(&self) -> bool {
        let target_idx = match self.vehicles.iter().position(|v| v.is_target) {
            Some(i) => i,
            None => return false,
        };
        let v = &self.vehicles[target_idx];

        match self.exit.side {
            ExitSide::Right => {
                v.orientation == Orientation::Horizontal
                    && v.row == self.exit.pos
                    && v.col + v.length - 1 == self.width - 1
            }
            ExitSide::Left => {
                v.orientation == Orientation::Horizontal
                    && v.row == self.exit.pos
                    && v.col == 0
            }
            ExitSide::Bottom => {
                v.orientation == Orientation::Vertical
                    && v.col == self.exit.pos
                    && v.row + v.length - 1 == self.height - 1
            }
            ExitSide::Top => {
                v.orientation == Orientation::Vertical
                    && v.col == self.exit.pos
                    && v.row == 0
            }
        }
    }

    /// Move the cursor one cell in the given direction.
    pub fn move_cursor_up(&mut self) {
        if self.cursor.1 > 0 {
            self.cursor.1 -= 1;
        }
    }

    pub fn move_cursor_down(&mut self) {
        if self.cursor.1 < self.height - 1 {
            self.cursor.1 += 1;
        }
    }

    pub fn move_cursor_left(&mut self) {
        if self.cursor.0 > 0 {
            self.cursor.0 -= 1;
        }
    }

    pub fn move_cursor_right(&mut self) {
        if self.cursor.0 < self.width - 1 {
            self.cursor.0 += 1;
        }
    }

    /// Toggle selection of the vehicle under the cursor.
    /// If a vehicle is already selected, deselect it.
    /// If cursor is on a vehicle, select it.
    pub fn toggle_select(&mut self) {
        if self.selected.is_some() {
            self.selected = None;
            return;
        }
        self.selected = self.vehicle_at(self.cursor.0, self.cursor.1);
    }

    /// Try to move the selected vehicle based on a key direction.
    /// Returns `true` if a move happened (counts as a "coup").
    pub fn try_move_selected(&mut self, dir: MoveDir) -> bool {
        let idx = match self.selected {
            Some(i) => i,
            None => return false,
        };
        self.try_move(idx, dir)
    }

    /// Map an arrow key direction to a MoveDir for the selected vehicle.
    /// Returns None if the direction doesn't match the vehicle's orientation.
    pub fn arrow_to_move_dir(&self, arrow: ArrowDir) -> Option<MoveDir> {
        let idx = self.selected?;
        let v = &self.vehicles[idx];
        match (v.orientation, arrow) {
            (Orientation::Horizontal, ArrowDir::Left) => Some(MoveDir::Backward),
            (Orientation::Horizontal, ArrowDir::Right) => Some(MoveDir::Forward),
            (Orientation::Vertical, ArrowDir::Up) => Some(MoveDir::Backward),
            (Orientation::Vertical, ArrowDir::Down) => Some(MoveDir::Forward),
            _ => None,
        }
    }
}

/// Arrow key directions (used for input mapping).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArrowDir {
    Up,
    Down,
    Left,
    Right,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::vehicle::VehicleId;

    fn simple_board() -> Board {
        // 6x6 board, exit on right at row 2
        // Target car A at (1,2) horizontal length 2
        // Blocker truck B at (3,0) vertical length 3 — blocks column 3
        let vehicles = vec![
            Vehicle {
                id: VehicleId('A'),
                orientation: Orientation::Horizontal,
                length: 2,
                col: 1,
                row: 2,
                is_target: true,
            },
            Vehicle {
                id: VehicleId('B'),
                orientation: Orientation::Vertical,
                length: 3,
                col: 3,
                row: 0,
                is_target: false,
            },
        ];
        Board::new(
            6,
            6,
            Exit {
                side: ExitSide::Right,
                pos: 2,
            },
            vehicles,
        )
    }

    #[test]
    fn occupancy_grid() {
        let board = simple_board();
        let occ = board.occupancy();
        // A at (1,2) and (2,2)
        assert_eq!(occ[2 * 6 + 1], Some(0));
        assert_eq!(occ[2 * 6 + 2], Some(0));
        // B at (3,0), (3,1), (3,2)
        assert_eq!(occ[0 * 6 + 3], Some(1));
        assert_eq!(occ[1 * 6 + 3], Some(1));
        assert_eq!(occ[2 * 6 + 3], Some(1));
        // Empty cells
        assert_eq!(occ[0 * 6 + 0], None);
        assert_eq!(occ[2 * 6 + 4], None);
    }

    #[test]
    fn vehicle_at_cell() {
        let board = simple_board();
        assert_eq!(board.vehicle_at(1, 2), Some(0));
        assert_eq!(board.vehicle_at(3, 1), Some(1));
        assert_eq!(board.vehicle_at(0, 0), None);
    }

    #[test]
    fn can_move_free_path() {
        let board = simple_board();
        // A can move left (col 0 is free)
        assert!(board.can_move(0, MoveDir::Backward));
        // A cannot move right — B is at (3,2)
        assert!(!board.can_move(0, MoveDir::Forward));
    }

    #[test]
    fn can_move_blocked_by_wall() {
        let mut board = simple_board();
        // Move A all the way left to col 0
        board.vehicles[0].col = 0;
        // A cannot move further left
        assert!(!board.can_move(0, MoveDir::Backward));
    }

    #[test]
    fn try_move_applies() {
        let mut board = simple_board();
        assert!(board.try_move(0, MoveDir::Backward));
        assert_eq!(board.vehicles[0].col, 0);
    }

    #[test]
    fn try_move_blocked() {
        let mut board = simple_board();
        assert!(!board.try_move(0, MoveDir::Forward));
        assert_eq!(board.vehicles[0].col, 1); // unchanged
    }

    #[test]
    fn is_solved_when_target_at_exit() {
        let mut board = simple_board();
        // Move B out of the way first
        board.vehicles[1].row = 3; // B now at (3,3)-(3,5)
        // Move A to (4,2) — tail at col 5 (width-1)
        board.vehicles[0].col = 4;
        assert!(board.is_solved());
    }

    #[test]
    fn is_not_solved_initially() {
        let board = simple_board();
        assert!(!board.is_solved());
    }

    #[test]
    fn is_solved_left_exit() {
        let vehicles = vec![Vehicle {
            id: VehicleId('A'),
            orientation: Orientation::Horizontal,
            length: 2,
            col: 0,
            row: 2,
            is_target: true,
        }];
        let board = Board::new(
            6,
            6,
            Exit {
                side: ExitSide::Left,
                pos: 2,
            },
            vehicles,
        );
        assert!(board.is_solved());
    }

    #[test]
    fn is_solved_bottom_exit() {
        let vehicles = vec![Vehicle {
            id: VehicleId('A'),
            orientation: Orientation::Vertical,
            length: 3,
            col: 2,
            row: 3,
            is_target: true,
        }];
        let board = Board::new(
            6,
            6,
            Exit {
                side: ExitSide::Bottom,
                pos: 2,
            },
            vehicles,
        );
        assert!(board.is_solved());
    }

    #[test]
    fn cursor_stays_in_bounds() {
        let mut board = simple_board();
        board.cursor = (0, 0);
        board.move_cursor_up();
        assert_eq!(board.cursor, (0, 0));
        board.move_cursor_left();
        assert_eq!(board.cursor, (0, 0));

        board.cursor = (5, 5);
        board.move_cursor_down();
        assert_eq!(board.cursor, (5, 5));
        board.move_cursor_right();
        assert_eq!(board.cursor, (5, 5));
    }

    #[test]
    fn toggle_select() {
        let mut board = simple_board();
        board.cursor = (1, 2); // on vehicle A
        board.toggle_select();
        assert_eq!(board.selected, Some(0));
        board.toggle_select();
        assert_eq!(board.selected, None);
    }

    #[test]
    fn toggle_select_empty_cell() {
        let mut board = simple_board();
        board.cursor = (0, 0); // empty
        board.toggle_select();
        assert_eq!(board.selected, None);
    }

    #[test]
    fn arrow_to_move_dir_matches_orientation() {
        let mut board = simple_board();
        board.selected = Some(0); // A is horizontal
        assert_eq!(
            board.arrow_to_move_dir(ArrowDir::Left),
            Some(MoveDir::Backward)
        );
        assert_eq!(
            board.arrow_to_move_dir(ArrowDir::Right),
            Some(MoveDir::Forward)
        );
        assert_eq!(board.arrow_to_move_dir(ArrowDir::Up), None);
        assert_eq!(board.arrow_to_move_dir(ArrowDir::Down), None);

        board.selected = Some(1); // B is vertical
        assert_eq!(
            board.arrow_to_move_dir(ArrowDir::Up),
            Some(MoveDir::Backward)
        );
        assert_eq!(
            board.arrow_to_move_dir(ArrowDir::Down),
            Some(MoveDir::Forward)
        );
        assert_eq!(board.arrow_to_move_dir(ArrowDir::Left), None);
    }
}
