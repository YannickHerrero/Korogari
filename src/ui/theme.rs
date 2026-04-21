use ratatui::style::Color;

pub const COLOR_PIPE: Color = Color::White;
pub const COLOR_ENTRY: Color = Color::Green;
pub const COLOR_EXIT: Color = Color::Red;
pub const COLOR_CURSOR: Color = Color::Yellow;
pub const COLOR_EMPTY_BG: Color = Color::DarkGray;
pub const COLOR_FIXED: Color = Color::Cyan;
pub const COLOR_TITLE: Color = Color::Cyan;
pub const COLOR_SUBTITLE: Color = Color::DarkGray;
pub const COLOR_MENU_ACTIVE: Color = Color::Yellow;

/// Tile dimensions in terminal characters.
pub const TILE_WIDTH: u16 = 7;
pub const TILE_HEIGHT: u16 = 3;
