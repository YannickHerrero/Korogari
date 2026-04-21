/// Central application state and screen management.
use crate::game::grid::Grid;
use crate::game::tile::{Direction, Tile, TileKind};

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
    pub grid: Grid,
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
            level_select: LevelSelectState::new(5),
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
        let grid = build_hardcoded_level();
        self.game = Some(GameState {
            grid,
            moves: 0,
            level_name: format!("Level {}", _level_index + 1),
        });
        self.screen = Screen::Game;
    }

    pub fn quit(&mut self) {
        self.running = false;
    }
}

/// Build a simple 4x4 hardcoded level for testing.
fn build_hardcoded_level() -> Grid {
    let mut grid = Grid::new(4, 4, (3, 3));

    // Entry at top-left, connecting East
    grid.set(0, 0, Tile::new(TileKind::Entry, &[Direction::E], false));

    // Straight horizontal pipes across row 0
    grid.set(
        1,
        0,
        Tile::new(TileKind::Straight, &[Direction::E, Direction::W], true),
    );
    grid.set(
        2,
        0,
        Tile::new(TileKind::Straight, &[Direction::E, Direction::W], true),
    );

    // Bend at (3,0): W-S
    grid.set(
        3,
        0,
        Tile::new(TileKind::Bend, &[Direction::W, Direction::S], true),
    );

    // Vertical pipe at (3,1): N-S
    grid.set(
        3,
        1,
        Tile::new(TileKind::Straight, &[Direction::N, Direction::S], true),
    );

    // Bend at (3,2): N-W
    grid.set(
        3,
        2,
        Tile::new(TileKind::Bend, &[Direction::N, Direction::W], true),
    );

    // Straight horizontal at (2,2): E-W
    grid.set(
        2,
        2,
        Tile::new(TileKind::Straight, &[Direction::E, Direction::W], true),
    );

    // Bend at (1,2): E-S
    grid.set(
        1,
        2,
        Tile::new(TileKind::Bend, &[Direction::E, Direction::S], true),
    );

    // Vertical at (1,3): N-S
    grid.set(
        1,
        3,
        Tile::new(TileKind::Straight, &[Direction::N, Direction::S], true),
    );

    // Exit at (1, 3) — actually let's put exit at bottom
    // Let me redo: exit at (0, 3) connecting E
    grid.set(0, 3, Tile::new(TileKind::Exit, &[Direction::E], false));

    // Bend at (1,3) changed to connect W-N
    grid.set(
        1,
        3,
        Tile::new(TileKind::Bend, &[Direction::W, Direction::N], true),
    );

    // Fill remaining cells with dummy pipes that need to be moved
    // (0,1), (1,1), (2,1), (0,2) — filler tiles
    grid.set(
        0,
        1,
        Tile::new(TileKind::Straight, &[Direction::N, Direction::S], true),
    );
    grid.set(
        1,
        1,
        Tile::new(TileKind::Straight, &[Direction::E, Direction::W], true),
    );
    grid.set(
        2,
        1,
        Tile::new(TileKind::Straight, &[Direction::N, Direction::S], true),
    );
    grid.set(
        0,
        2,
        Tile::new(TileKind::Straight, &[Direction::E, Direction::W], true),
    );

    // (2,3) is a filler
    grid.set(
        2,
        3,
        Tile::new(TileKind::Straight, &[Direction::E, Direction::W], true),
    );

    // (3,3) is the empty cell — already set by Grid::new

    grid
}
