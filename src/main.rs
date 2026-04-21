mod app;
mod event;
mod game;
mod ui;

use std::io;
use std::panic;
use std::time::Duration;

use anyhow::Result;
use crossterm::event::{KeyCode, KeyEventKind};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::prelude::*;
use ratatui::widgets::{Block, Borders, Paragraph};

use app::{App, HomeMenuItem, Screen};
use game::tile::Direction as TileDir;
use ui::widgets::GridWidget;

const TICK_RATE: Duration = Duration::from_millis(100);

fn main() -> Result<()> {
    let original_hook = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        let _ = restore_terminal();
        original_hook(info);
    }));

    setup_terminal()?;
    let mut terminal = Terminal::new(CrosstermBackend::new(io::stdout()))?;

    let result = run(&mut terminal);

    restore_terminal()?;

    result
}

fn setup_terminal() -> Result<()> {
    enable_raw_mode()?;
    execute!(io::stdout(), EnterAlternateScreen)?;
    Ok(())
}

fn restore_terminal() -> Result<()> {
    disable_raw_mode()?;
    execute!(io::stdout(), LeaveAlternateScreen)?;
    Ok(())
}

fn run(terminal: &mut Terminal<CrosstermBackend<io::Stdout>>) -> Result<()> {
    let mut app = App::new();

    while app.running {
        terminal.draw(|frame| draw(frame, &app))?;

        if let Some(key) = event::poll_key_event(TICK_RATE)? {
            if key.kind != KeyEventKind::Press {
                continue;
            }
            handle_input(&mut app, key.code);
        }
    }

    Ok(())
}

fn handle_input(app: &mut App, key: KeyCode) {
    match app.screen {
        Screen::Home => handle_home_input(app, key),
        Screen::LevelSelect => handle_level_select_input(app, key),
        Screen::Game => handle_game_input(app, key),
        Screen::Victory => handle_victory_input(app, key),
    }
}

fn handle_home_input(app: &mut App, key: KeyCode) {
    match key {
        KeyCode::Char('q') | KeyCode::Esc => app.quit(),
        KeyCode::Up | KeyCode::Char('k') => app.home_menu_up(),
        KeyCode::Down | KeyCode::Char('j') => app.home_menu_down(),
        KeyCode::Enter | KeyCode::Char(' ') => app.home_menu_select(),
        _ => {}
    }
}

fn handle_level_select_input(app: &mut App, key: KeyCode) {
    match key {
        KeyCode::Esc | KeyCode::Char('q') => app.screen = Screen::Home,
        KeyCode::Up | KeyCode::Char('k') => {
            if app.level_select.selected > 0 {
                app.level_select.selected -= 1;
            }
        }
        KeyCode::Down | KeyCode::Char('j') => {
            if app.level_select.selected < app.level_select.num_levels - 1 {
                app.level_select.selected += 1;
            }
        }
        KeyCode::Enter | KeyCode::Char(' ') => {
            let level = app.level_select.selected;
            app.start_game(level);
        }
        _ => {}
    }
}

fn handle_game_input(app: &mut App, key: KeyCode) {
    if let Some(ref mut state) = app.game {
        match key {
            KeyCode::Esc => app.screen = Screen::LevelSelect,
            KeyCode::Up | KeyCode::Char('k') => state.grid.move_cursor(TileDir::N),
            KeyCode::Down | KeyCode::Char('j') => state.grid.move_cursor(TileDir::S),
            KeyCode::Left | KeyCode::Char('h') => state.grid.move_cursor(TileDir::W),
            KeyCode::Right | KeyCode::Char('l') => state.grid.move_cursor(TileDir::E),
            KeyCode::Enter | KeyCode::Char(' ') => {
                if state.grid.try_slide_at_cursor() {
                    state.moves += 1;
                }
            }
            KeyCode::Char('r') => {
                let level = app.level_select.selected;
                app.start_game(level);
                return;
            }
            _ => {}
        }
    }
}

fn handle_victory_input(app: &mut App, key: KeyCode) {
    match key {
        KeyCode::Esc => app.screen = Screen::LevelSelect,
        KeyCode::Enter => {} // stub: next level
        _ => {}
    }
}

// ─── Drawing ────────────────────────────────────────────────────────────────

fn draw(frame: &mut Frame, app: &App) {
    match app.screen {
        Screen::Home => draw_home(frame, app),
        Screen::LevelSelect => draw_level_select(frame, app),
        Screen::Game => draw_game(frame, app),
        Screen::Victory => {}
    }
}

fn draw_home(frame: &mut Frame, app: &App) {
    let area = frame.area();

    let title = vec![
        "╦╔═╔═╗╦═╗╔═╗╔═╗╔═╗╦═╗╦",
        "╠╩╗║ ║╠╦╝║ ║║ ╦╠═╣╠╦╝║",
        "╩ ╩╚═╝╩╚═╚═╝╚═╝╩ ╩╩╚═╩",
    ];

    let subtitle = "ころがり — A sliding pipe puzzle";

    let menu_items: Vec<String> = HomeMenuItem::ALL
        .iter()
        .enumerate()
        .map(|(i, item)| {
            if i == app.home_selection {
                format!("  ▶ {}  ", item.label())
            } else {
                format!("    {}  ", item.label())
            }
        })
        .collect();

    let mut lines: Vec<Line> = Vec::new();

    let total_height = 3 + 2 + 1 + 2 + menu_items.len();
    let v_pad = area.height.saturating_sub(total_height as u16) / 2;
    for _ in 0..v_pad {
        lines.push(Line::from(""));
    }

    for row in &title {
        lines.push(Line::from(Span::styled(
            *row,
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )));
    }

    lines.push(Line::from(""));

    lines.push(Line::from(Span::styled(
        subtitle,
        Style::default().fg(Color::DarkGray),
    )));

    lines.push(Line::from(""));
    lines.push(Line::from(""));

    for (i, item) in menu_items.iter().enumerate() {
        let style = if i == app.home_selection {
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::White)
        };
        lines.push(Line::from(Span::styled(item.clone(), style)));
    }

    let paragraph = Paragraph::new(lines).alignment(Alignment::Center);
    frame.render_widget(paragraph, area);
}

fn draw_level_select(frame: &mut Frame, app: &App) {
    let area = frame.area();
    let block = Block::default()
        .title(" Level Select ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let mut lines: Vec<Line> = Vec::new();
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "Select a level",
        Style::default()
            .fg(Color::White)
            .add_modifier(Modifier::BOLD),
    )));
    lines.push(Line::from(""));

    for i in 0..app.level_select.num_levels {
        let marker = if i == app.level_select.selected {
            "▶"
        } else {
            " "
        };
        let style = if i == app.level_select.selected {
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::White)
        };
        lines.push(Line::from(Span::styled(
            format!("  {} Level {}  ○", marker, i + 1),
            style,
        )));
    }

    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "Enter: play  |  Esc: back",
        Style::default().fg(Color::DarkGray),
    )));

    let paragraph = Paragraph::new(lines).alignment(Alignment::Center);
    frame.render_widget(paragraph, inner);
}

fn draw_game(frame: &mut Frame, app: &App) {
    let state = match &app.game {
        Some(s) => s,
        None => return,
    };

    let area = frame.area();

    // Layout: game grid on left/center, info bar at bottom
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(3)])
        .split(area);

    let grid_area = chunks[0];
    let info_area = chunks[1];

    // Render grid
    let grid_widget = GridWidget {
        grid: &state.grid,
    };
    frame.render_widget(grid_widget, grid_area);

    // Render info bar
    let info_block = Block::default()
        .borders(Borders::TOP)
        .border_style(Style::default().fg(Color::DarkGray));
    let info_text = format!(
        " {}  │  Moves: {}  │  ←↑↓→/hjkl: move  Space/Enter: slide  r: reset  Esc: menu",
        state.level_name, state.moves
    );
    let info = Paragraph::new(info_text)
        .style(Style::default().fg(Color::Gray))
        .block(info_block);
    frame.render_widget(info, info_area);
}
