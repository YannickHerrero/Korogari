use serde::Deserialize;

/// A unique identifier for a vehicle (single uppercase letter).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
pub struct VehicleId(pub char);

impl std::fmt::Display for VehicleId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Vehicle orientation on the board.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
pub enum Orientation {
    /// Horizontal — occupies cells to the right of head.
    #[serde(rename = "H")]
    Horizontal,
    /// Vertical — occupies cells below the head.
    #[serde(rename = "V")]
    Vertical,
}

/// Movement direction for a vehicle (constrained by orientation).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveDir {
    /// Left (horizontal) or Up (vertical) — toward lower col/row.
    Backward,
    /// Right (horizontal) or Down (vertical) — toward higher col/row.
    Forward,
}

impl MoveDir {
    /// The delta to apply to the relevant axis (col for H, row for V).
    pub fn delta(self) -> i8 {
        match self {
            MoveDir::Backward => -1,
            MoveDir::Forward => 1,
        }
    }
}

/// A vehicle on the parking board.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Vehicle {
    pub id: VehicleId,
    pub orientation: Orientation,
    /// Length in cells (2 = car, 3 = truck).
    pub length: u8,
    /// Position of the top-left cell: (col, row).
    pub col: u8,
    pub row: u8,
    /// Whether this is the target vehicle that must reach the exit.
    pub is_target: bool,
}

impl Vehicle {
    /// All cells occupied by this vehicle as (col, row) pairs.
    pub fn cells(&self) -> Vec<(u8, u8)> {
        (0..self.length)
            .map(|i| match self.orientation {
                Orientation::Horizontal => (self.col + i, self.row),
                Orientation::Vertical => (self.col, self.row + i),
            })
            .collect()
    }

    /// The head position (top-left cell).
    pub fn head(&self) -> (u8, u8) {
        (self.col, self.row)
    }

    /// The tail position (bottom-right cell).
    pub fn tail(&self) -> (u8, u8) {
        match self.orientation {
            Orientation::Horizontal => (self.col + self.length - 1, self.row),
            Orientation::Vertical => (self.col, self.row + self.length - 1),
        }
    }

    /// Apply a one-cell move in the given direction. Does NOT check bounds.
    pub fn apply_move(&mut self, dir: MoveDir) {
        let d = dir.delta();
        match self.orientation {
            Orientation::Horizontal => self.col = (self.col as i8 + d) as u8,
            Orientation::Vertical => self.row = (self.row as i8 + d) as u8,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn car(id: char, orientation: Orientation, col: u8, row: u8, target: bool) -> Vehicle {
        Vehicle {
            id: VehicleId(id),
            orientation,
            length: 2,
            col,
            row,
            is_target: target,
        }
    }

    fn truck(id: char, orientation: Orientation, col: u8, row: u8) -> Vehicle {
        Vehicle {
            id: VehicleId(id),
            orientation,
            length: 3,
            col,
            row,
            is_target: false,
        }
    }

    #[test]
    fn horizontal_car_cells() {
        let v = car('A', Orientation::Horizontal, 1, 2, true);
        assert_eq!(v.cells(), vec![(1, 2), (2, 2)]);
        assert_eq!(v.head(), (1, 2));
        assert_eq!(v.tail(), (2, 2));
    }

    #[test]
    fn vertical_truck_cells() {
        let v = truck('B', Orientation::Vertical, 3, 0);
        assert_eq!(v.cells(), vec![(3, 0), (3, 1), (3, 2)]);
        assert_eq!(v.head(), (3, 0));
        assert_eq!(v.tail(), (3, 2));
    }

    #[test]
    fn apply_move_horizontal() {
        let mut v = car('A', Orientation::Horizontal, 2, 3, false);
        v.apply_move(MoveDir::Forward);
        assert_eq!(v.col, 3);
        assert_eq!(v.row, 3);
        v.apply_move(MoveDir::Backward);
        assert_eq!(v.col, 2);
    }

    #[test]
    fn apply_move_vertical() {
        let mut v = truck('C', Orientation::Vertical, 0, 1);
        v.apply_move(MoveDir::Forward);
        assert_eq!(v.row, 2);
        v.apply_move(MoveDir::Backward);
        assert_eq!(v.row, 1);
    }
}
