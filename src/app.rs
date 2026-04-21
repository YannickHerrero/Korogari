/// Central application state and screen management.
use crate::game::board::{Board, Exit, ExitSide};
use crate::game::vehicle::{Orientation, Vehicle, VehicleId};

/// Which screen is currently active.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Screen {
    Home,
    LevelSelect,
    Game,
    Victory,
}

/// Menu items on the home screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HomeMenuItem {
    Play,
    HowToPlay,
    Quit,
}

impl HomeMenuItem {
    pub const ALL: [HomeMenuItem; 3] = [
        HomeMenuItem::Play,
        HomeMenuItem::HowToPlay,
        HomeMenuItem::Quit,
    ];

    pub fn label(self) -> &'static str {
        match self {
            HomeMenuItem::Play => "Play",
            HomeMenuItem::HowToPlay => "How to Play",
            HomeMenuItem::Quit => "Quit",
        }
    }
}

/// State for the level selection screen.
pub struct LevelSelectState {
    pub selected: usize,
    pub num_levels: usize,
}

impl LevelSelectState {
    pub fn new(num_levels: usize) -> Self {
        Self {
            selected: 0,
            num_levels,
        }
    }
}

/// State for an active game.
pub struct GameState {
    pub board: Board,
    pub moves: u32,
    pub level_name: String,
}

pub struct App {
    pub screen: Screen,
    pub running: bool,
    pub home_selection: usize,
    pub level_select: LevelSelectState,
    pub game: Option<GameState>,
}

impl App {
    pub fn new() -> Self {
        Self {
            screen: Screen::Home,
            running: true,
            home_selection: 0,
            level_select: LevelSelectState::new(6),
            game: None,
        }
    }

    pub fn home_menu_up(&mut self) {
        if self.home_selection > 0 {
            self.home_selection -= 1;
        }
    }

    pub fn home_menu_down(&mut self) {
        if self.home_selection < HomeMenuItem::ALL.len() - 1 {
            self.home_selection += 1;
        }
    }

    pub fn home_menu_select(&mut self) {
        match HomeMenuItem::ALL[self.home_selection] {
            HomeMenuItem::Play => self.screen = Screen::LevelSelect,
            HomeMenuItem::HowToPlay => {} // stub for v1
            HomeMenuItem::Quit => self.running = false,
        }
    }

    /// Start a game with the given level index (hardcoded for now).
    pub fn start_game(&mut self, _level_index: usize) {
        let board = build_hardcoded_level();
        self.game = Some(GameState {
            board,
            moves: 0,
            level_name: format!("Level {}", _level_index + 1),
        });
        self.screen = Screen::Game;
    }

    pub fn quit(&mut self) {
        self.running = false;
    }
}

/// Build a hardcoded 6x6 level for testing the parking mechanic.
///
/// Layout (exit on right at row 2):
/// ```text
///   0 1 2 3 4 5
/// 0 . . . B . .
/// 1 . C C B . .
/// 2 . A A B . .  → EXIT
/// 3 . . . . . D
/// 4 . . E E . D
/// 5 . . . . . .
/// ```
/// Solution: move B down, then slide A right to exit.
fn build_hardcoded_level() -> Board {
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
        Vehicle {
            id: VehicleId('C'),
            orientation: Orientation::Horizontal,
            length: 2,
            col: 1,
            row: 1,
            is_target: false,
        },
        Vehicle {
            id: VehicleId('D'),
            orientation: Orientation::Vertical,
            length: 2,
            col: 5,
            row: 3,
            is_target: false,
        },
        Vehicle {
            id: VehicleId('E'),
            orientation: Orientation::Horizontal,
            length: 2,
            col: 2,
            row: 4,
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
