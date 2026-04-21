/// Central application state and screen management.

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

pub struct App {
    pub screen: Screen,
    pub running: bool,
    pub home_selection: usize,
}

impl App {
    pub fn new() -> Self {
        Self {
            screen: Screen::Home,
            running: true,
            home_selection: 0,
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

    pub fn quit(&mut self) {
        self.running = false;
    }
}
