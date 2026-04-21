mod app;
mod event;
mod game;

use std::io;
use std::panic;
use std::time::Duration;

use anyhow::Result;
use crossterm::event::{KeyCode, KeyEventKind};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::prelude::*;
use ratatui::widgets::{Block, Borders, Paragraph};

use app::{App, HomeMenuItem, Screen};

const TICK_RATE: Duration = Duration::from_millis(100);

fn main() -> Result<()> {
    // Install a panic hook that restores the terminal before printing the panic.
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
        terminal.draw(|frame| ui(frame, &app))?;

        if let Some(key) = event::poll_key_event(TICK_RATE)? {
            // Only handle key press events (ignore release/repeat on some terminals)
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
        Screen::Home => match key {
            KeyCode::Char('q') | KeyCode::Esc => app.quit(),
            KeyCode::Up | KeyCode::Char('k') => app.home_menu_up(),
            KeyCode::Down | KeyCode::Char('j') => app.home_menu_down(),
            KeyCode::Enter | KeyCode::Char(' ') => app.home_menu_select(),
            _ => {}
        },
        Screen::LevelSelect => match key {
            KeyCode::Esc | KeyCode::Char('q') => app.screen = Screen::Home,
            _ => {}
        },
        Screen::Game => match key {
            KeyCode::Esc | KeyCode::Char('q') => app.screen = Screen::LevelSelect,
            _ => {}
        },
        Screen::Victory => match key {
            KeyCode::Esc => app.screen = Screen::LevelSelect,
            KeyCode::Enter => {} // stub: next level
            _ => {}
        },
    }
}

fn ui(frame: &mut Frame, app: &App) {
    match app.screen {
        Screen::Home => draw_home(frame, app),
        Screen::LevelSelect => draw_level_select_stub(frame),
        Screen::Game => draw_game_stub(frame),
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

    // Build the full centered text block
    let mut lines: Vec<Line> = Vec::new();

    // Vertical padding
    let total_height = 3 + 2 + 1 + 2 + menu_items.len();
    let v_pad = area.height.saturating_sub(total_height as u16) / 2;
    for _ in 0..v_pad {
        lines.push(Line::from(""));
    }

    // Title
    for row in &title {
        lines.push(Line::from(Span::styled(
            *row,
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )));
    }

    lines.push(Line::from(""));

    // Subtitle
    lines.push(Line::from(Span::styled(
        subtitle,
        Style::default().fg(Color::DarkGray),
    )));

    lines.push(Line::from(""));
    lines.push(Line::from(""));

    // Menu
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

fn draw_level_select_stub(frame: &mut Frame) {
    let area = frame.area();
    let block = Block::default()
        .title(" Level Select ")
        .borders(Borders::ALL);
    let text = Paragraph::new("Level selection — coming soon\n\nPress Esc to go back")
        .alignment(Alignment::Center)
        .block(block);
    frame.render_widget(text, area);
}

fn draw_game_stub(frame: &mut Frame) {
    let area = frame.area();
    let block = Block::default()
        .title(" Game ")
        .borders(Borders::ALL);
    let text = Paragraph::new("Game screen — coming soon\n\nPress Esc to go back")
        .alignment(Alignment::Center)
        .block(block);
    frame.render_widget(text, area);
}
