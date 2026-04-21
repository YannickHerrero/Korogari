use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::widgets::Widget;

use crate::game::board::{Board, ExitSide};
use crate::ui::theme;

/// Widget that renders the parking board.
pub struct BoardWidget<'a> {
    pub board: &'a Board,
}

impl<'a> Widget for BoardWidget<'a> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let cw = theme::CELL_WIDTH;
        let ch = theme::CELL_HEIGHT;

        let grid_w = self.board.width as u16 * cw;
        let grid_h = self.board.height as u16 * ch;

        // Center the grid in the available area
        let offset_x = area.x + area.width.saturating_sub(grid_w) / 2;
        let offset_y = area.y + area.height.saturating_sub(grid_h) / 2;

        let occ = self.board.occupancy();

        // Draw empty cells first
        for row in 0..self.board.height {
            for col in 0..self.board.width {
                let cell_x = offset_x + col as u16 * cw;
                let cell_y = offset_y + row as u16 * ch;

                if cell_x + cw > area.x + area.width || cell_y + ch > area.y + area.height {
                    continue;
                }

                let idx = row as usize * self.board.width as usize + col as usize;
                if occ[idx].is_none() {
                    render_empty_cell(cell_x, cell_y, cw, ch, buf);
                }
            }
        }

        // Draw vehicles
        for (vi, vehicle) in self.board.vehicles.iter().enumerate() {
            let color = if vehicle.is_target {
                theme::COLOR_TARGET
            } else {
                theme::VEHICLE_COLORS[vi % theme::VEHICLE_COLORS.len()]
            };

            let is_selected = self.board.selected == Some(vi);

            for (c, r) in vehicle.cells() {
                let cell_x = offset_x + c as u16 * cw;
                let cell_y = offset_y + r as u16 * ch;

                if cell_x + cw > area.x + area.width || cell_y + ch > area.y + area.height {
                    continue;
                }

                render_vehicle_cell(
                    cell_x,
                    cell_y,
                    cw,
                    ch,
                    buf,
                    vehicle.id.0,
                    color,
                    is_selected,
                    vehicle.is_target,
                );
            }
        }

        // Draw exit marker
        render_exit_marker(self.board, offset_x, offset_y, cw, ch, buf);

        // Draw cursor
        let cursor_x = offset_x + self.board.cursor.0 as u16 * cw;
        let cursor_y = offset_y + self.board.cursor.1 as u16 * ch;
        if cursor_x + cw <= area.x + area.width && cursor_y + ch <= area.y + area.height {
            draw_cursor_border(cursor_x, cursor_y, cw, ch, buf);
        }
    }
}

fn render_empty_cell(x: u16, y: u16, w: u16, h: u16, buf: &mut Buffer) {
    let style = Style::default().fg(theme::COLOR_EMPTY_BG);
    for dy in 0..h {
        for dx in 0..w {
            let px = x + dx;
            let py = y + dy;
            if px < buf.area().width && py < buf.area().height {
                buf[(px, py)].set_char('·').set_style(style);
            }
        }
    }
}

fn render_vehicle_cell(
    x: u16,
    y: u16,
    w: u16,
    h: u16,
    buf: &mut Buffer,
    id_char: char,
    color: ratatui::style::Color,
    is_selected: bool,
    is_target: bool,
) {
    let style = if is_selected {
        Style::default()
            .fg(Color::Black)
            .bg(color)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(color).add_modifier(Modifier::BOLD)
    };

    // Fill the cell with block characters or the vehicle letter
    for dy in 0..h {
        for dx in 0..w {
            let px = x + dx;
            let py = y + dy;
            if px < buf.area().width && py < buf.area().height {
                if is_selected {
                    buf[(px, py)].set_char('█').set_style(style);
                } else {
                    buf[(px, py)].set_char('▒').set_style(style);
                }
            }
        }
    }

    // Draw the vehicle ID letter in the center
    let center_x = x + w / 2;
    let center_y = y + h / 2;
    if center_x < buf.area().width && center_y < buf.area().height {
        let label_style = if is_selected {
            Style::default()
                .fg(Color::Black)
                .bg(color)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(color).add_modifier(Modifier::BOLD)
        };

        let ch = if is_target { '★' } else { id_char };
        buf[(center_x, center_y)].set_char(ch).set_style(label_style);
    }
}

fn render_exit_marker(
    board: &Board,
    offset_x: u16,
    offset_y: u16,
    cw: u16,
    ch: u16,
    buf: &mut Buffer,
) {
    let style = Style::default()
        .fg(theme::COLOR_EXIT_MARKER)
        .add_modifier(Modifier::BOLD);

    match board.exit.side {
        ExitSide::Right => {
            // Draw arrow on the right edge at the exit row
            let marker_x = offset_x + board.width as u16 * cw;
            let marker_y = offset_y + board.exit.pos as u16 * ch + ch / 2;
            if marker_x < buf.area().width && marker_y < buf.area().height {
                buf[(marker_x, marker_y)]
                    .set_symbol("▶")
                    .set_style(style);
            }
        }
        ExitSide::Left => {
            let marker_x = offset_x.saturating_sub(1);
            let marker_y = offset_y + board.exit.pos as u16 * ch + ch / 2;
            if marker_x < buf.area().width && marker_y < buf.area().height {
                buf[(marker_x, marker_y)]
                    .set_symbol("◀")
                    .set_style(style);
            }
        }
        ExitSide::Top => {
            let marker_x = offset_x + board.exit.pos as u16 * cw + cw / 2;
            let marker_y = offset_y.saturating_sub(1);
            if marker_x < buf.area().width && marker_y < buf.area().height {
                buf[(marker_x, marker_y)]
                    .set_symbol("▲")
                    .set_style(style);
            }
        }
        ExitSide::Bottom => {
            let marker_x = offset_x + board.exit.pos as u16 * cw + cw / 2;
            let marker_y = offset_y + board.height as u16 * ch;
            if marker_x < buf.area().width && marker_y < buf.area().height {
                buf[(marker_x, marker_y)]
                    .set_symbol("▼")
                    .set_style(style);
            }
        }
    }
}

/// Draw a colored border around the cursor cell.
fn draw_cursor_border(x: u16, y: u16, w: u16, h: u16, buf: &mut Buffer) {
    let style = Style::default()
        .fg(theme::COLOR_CURSOR)
        .add_modifier(Modifier::BOLD);

    let x0 = x;
    let y0 = y;
    let x1 = x + w.saturating_sub(1);
    let y1 = y + h.saturating_sub(1);

    // Corners
    set_if_valid(buf, x0, y0, "┌", style);
    set_if_valid(buf, x1, y0, "┐", style);
    set_if_valid(buf, x0, y1, "└", style);
    set_if_valid(buf, x1, y1, "┘", style);

    // Top and bottom edges
    for px in (x0 + 1)..x1 {
        set_if_valid(buf, px, y0, "─", style);
        set_if_valid(buf, px, y1, "─", style);
    }

    // Left and right edges
    for py in (y0 + 1)..y1 {
        set_if_valid(buf, x0, py, "│", style);
        set_if_valid(buf, x1, py, "│", style);
    }
}

fn set_if_valid(buf: &mut Buffer, x: u16, y: u16, symbol: &str, style: Style) {
    if x < buf.area().width && y < buf.area().height {
        buf[(x, y)].set_symbol(symbol).set_style(style);
    }
}

use ratatui::style::Color;
