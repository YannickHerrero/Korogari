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

    /// Start a game with the given level index.
    pub fn start_game(&mut self, level_index: usize) {
        let levels = build_all_levels();
        let board = levels
            .into_iter()
            .nth(level_index)
            .unwrap_or_else(|| build_all_levels().into_iter().next().expect("at least one level"));
        self.game = Some(GameState {
            board,
            moves: 0,
            level_name: format!("Level {}", level_index + 1),
        });
        self.screen = Screen::Game;
    }

    pub fn quit(&mut self) {
        self.running = false;
    }
}

fn v(id: char, o: Orientation, len: u8, col: u8, row: u8, target: bool) -> Vehicle {
    Vehicle {
        id: VehicleId(id),
        orientation: o,
        length: len,
        col,
        row,
        is_target: target,
    }
}

fn build_all_levels() -> Vec<Board> {
    let h = Orientation::Horizontal;
    let vi = Orientation::Vertical;
    let exit_r = |row| Exit { side: ExitSide::Right, pos: row };

    vec![
        // Level 1 — Tutorial (1 move)
        //   0 1 2 3 4 5
        // 0 . . . . . .
        // 1 . . . . . .
        // 2 . . . A A .  → EXIT
        // 3 . . . . . .
        // 4 . . . . . .
        // 5 . . . . . .
        Board::new(6, 6, exit_r(2), vec![
            v('A', h, 2, 3, 2, true),
        ]),

        // Level 2 — Two vehicles (2 moves)
        //   0 1 2 3 4 5
        // 0 . . . . . .
        // 1 . . . . . .
        // 2 . A A . B .  → EXIT
        // 3 . . . . B .
        // 4 . . . . . .
        // 5 . . . . . .
        Board::new(6, 6, exit_r(2), vec![
            v('A', h, 2, 1, 2, true),
            v('B', vi, 2, 4, 2, false),
        ]),

        // Level 3 — Three vehicles (~4 moves)
        //   0 1 2 3 4 5
        // 0 . . . C . .
        // 1 . . . C . .
        // 2 A A . C . .  → EXIT
        // 3 . . . . . .
        // 4 . B B . . .
        // 5 . . . . . .
        Board::new(6, 6, exit_r(2), vec![
            v('A', h, 2, 0, 2, true),
            v('B', h, 2, 1, 4, false),
            v('C', vi, 3, 3, 0, false),
        ]),

        // Level 4 — Intermediate (~6 moves)
        //   0 1 2 3 4 5
        // 0 . . B . . .
        // 1 . . B . E E
        // 2 A A B . . .  → EXIT
        // 3 . . . D . .
        // 4 . C C D . .
        // 5 . . . . . .
        Board::new(6, 6, exit_r(2), vec![
            v('A', h, 2, 0, 2, true),
            v('B', vi, 3, 2, 0, false),
            v('C', h, 2, 1, 4, false),
            v('D', vi, 2, 3, 3, false),
            v('E', h, 2, 4, 1, false),
        ]),

        // Level 5 — Trucks (~10 moves)
        //   0 1 2 3 4 5
        // 0 B . . F F F
        // 1 B . D . . .
        // 2 A A D . . .  → EXIT
        // 3 . . D . E .
        // 4 . C C C E .
        // 5 . . . . . .
        Board::new(6, 6, exit_r(2), vec![
            v('A', h, 2, 0, 2, true),
            v('B', vi, 2, 0, 0, false),
            v('C', h, 3, 1, 4, false),
            v('D', vi, 3, 2, 1, false),
            v('E', vi, 2, 4, 3, false),
            v('F', h, 3, 3, 0, false),
        ]),

        // Level 6 — Hard (~15+ moves)
        //   0 1 2 3 4 5
        // 0 B . . E . G
        // 1 B . . E . G
        // 2 A A . . F G  → EXIT
        // 3 . C C C F .
        // 4 . . . D . .
        // 5 . . . D . .
        Board::new(6, 6, exit_r(2), vec![
            v('A', h, 2, 0, 2, true),
            v('B', vi, 2, 0, 0, false),
            v('C', h, 3, 1, 3, false),
            v('D', vi, 2, 3, 4, false),
            v('E', vi, 2, 3, 0, false),
            v('F', vi, 2, 4, 2, false),
            v('G', vi, 3, 5, 0, false),
        ]),
    ]
}
