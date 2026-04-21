use ratatui::style::Color;

pub const COLOR_CURSOR: Color = Color::Yellow;
pub const COLOR_EMPTY_BG: Color = Color::DarkGray;
pub const COLOR_TITLE: Color = Color::Cyan;
pub const COLOR_SUBTITLE: Color = Color::DarkGray;
pub const COLOR_MENU_ACTIVE: Color = Color::Yellow;
pub const COLOR_EXIT_MARKER: Color = Color::Green;

/// Target vehicle color (red).
pub const COLOR_TARGET: Color = Color::Red;

/// Vehicle color palette (indexed by vehicle order, wraps around).
/// Avoids red to prevent confusion with the target vehicle.
pub const VEHICLE_COLORS: [Color; 10] = [
    Color::Blue,
    Color::Green,
    Color::Magenta,
    Color::Cyan,
    Color::Yellow,
    Color::LightBlue,
    Color::LightGreen,
    Color::LightMagenta,
    Color::LightCyan,
    Color::White,
];

/// Cell dimensions in terminal characters.
pub const CELL_WIDTH: u16 = 5;
pub const CELL_HEIGHT: u16 = 3;
