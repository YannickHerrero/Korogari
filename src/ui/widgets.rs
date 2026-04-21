use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::widgets::Widget;

use crate::game::grid::Grid;
use crate::game::tile::TileKind;
use crate::ui::theme;

/// Widget that renders the entire puzzle grid.
pub struct GridWidget<'a> {
    pub grid: &'a Grid,
}

impl<'a> Widget for GridWidget<'a> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let tw = theme::TILE_WIDTH;
        let th = theme::TILE_HEIGHT;

        // Total grid size in characters
        let grid_w = self.grid.width as u16 * tw;
        let grid_h = self.grid.height as u16 * th;

        // Center the grid in the available area
        let offset_x = area.x + area.width.saturating_sub(grid_w) / 2;
        let offset_y = area.y + area.height.saturating_sub(grid_h) / 2;

        for row in 0..self.grid.height {
            for col in 0..self.grid.width {
                let cell_x = offset_x + col as u16 * tw;
                let cell_y = offset_y + row as u16 * th;

                let cell_rect = Rect::new(cell_x, cell_y, tw, th);

                // Skip if completely outside the buffer
                if cell_x >= area.x + area.width || cell_y >= area.y + area.height {
                    continue;
                }

                let is_cursor = (col, row) == self.grid.cursor;
                let is_empty = (col, row) == self.grid.empty;

                if is_empty {
                    render_empty_cell(cell_rect, buf, is_cursor);
                } else if let Some(tile) = self.grid.get(col, row) {
                    render_tile(cell_rect, buf, tile, is_cursor);
                }
            }
        }
    }
}

/// Render an empty cell with a dim background.
fn render_empty_cell(area: Rect, buf: &mut Buffer, is_cursor: bool) {
    let style = if is_cursor {
        Style::default()
            .fg(theme::COLOR_CURSOR)
            .bg(theme::COLOR_EMPTY_BG)
    } else {
        Style::default().fg(theme::COLOR_EMPTY_BG)
    };

    for y in area.y..area.y + area.height {
        for x in area.x..area.x + area.width {
            if x < buf.area().width && y < buf.area().height {
                buf[(x, y)].set_char('░').set_style(style);
            }
        }
    }

    if is_cursor {
        draw_cursor_border(area, buf);
    }
}

/// Render a tile with its pipe character centered.
fn render_tile(
    area: Rect,
    buf: &mut Buffer,
    tile: &crate::game::tile::Tile,
    is_cursor: bool,
) {
    let pipe = tile.pipe_char();
    let fg = match tile.kind {
        TileKind::Entry => theme::COLOR_ENTRY,
        TileKind::Exit => theme::COLOR_EXIT,
        _ if !tile.movable => theme::COLOR_FIXED,
        _ => theme::COLOR_PIPE,
    };

    let style = Style::default().fg(fg).add_modifier(Modifier::BOLD);

    // Draw the pipe connections as lines inside the cell.
    // Cell layout (7 wide x 3 tall):
    //   col: 0 1 2 3 4 5 6
    //   row 0:       N
    //   row 1: W   [center]   E
    //   row 2:       S
    let center_x = area.x + area.width / 2;
    let center_y = area.y + area.height / 2;

    // Clear the cell area first
    let bg_style = Style::default().fg(fg);
    for y in area.y..area.y + area.height {
        for x in area.x..area.x + area.width {
            if x < buf.area().width && y < buf.area().height {
                buf[(x, y)].set_char(' ').set_style(bg_style);
            }
        }
    }

    // Draw center character
    if center_x < buf.area().width && center_y < buf.area().height {
        buf[(center_x, center_y)]
            .set_symbol(pipe)
            .set_style(style);
    }

    // Draw connection lines extending from center
    // North: draw vertical line from center up
    if tile.connections[0] && center_y > area.y {
        for y in area.y..center_y {
            if center_x < buf.area().width && y < buf.area().height {
                buf[(center_x, y)].set_symbol("┃").set_style(style);
            }
        }
    }

    // South: draw vertical line from center down
    if tile.connections[2] {
        for y in (center_y + 1)..area.y + area.height {
            if center_x < buf.area().width && y < buf.area().height {
                buf[(center_x, y)].set_symbol("┃").set_style(style);
            }
        }
    }

    // West: draw horizontal line from center left
    if tile.connections[3] {
        for x in area.x..center_x {
            if x < buf.area().width && center_y < buf.area().height {
                buf[(x, center_y)].set_symbol("━").set_style(style);
            }
        }
    }

    // East: draw horizontal line from center right
    if tile.connections[1] {
        for x in (center_x + 1)..area.x + area.width {
            if x < buf.area().width && center_y < buf.area().height {
                buf[(x, center_y)].set_symbol("━").set_style(style);
            }
        }
    }

    // Draw entry/exit marker
    match tile.kind {
        TileKind::Entry => {
            let marker_x = area.x;
            if marker_x < buf.area().width && center_y < buf.area().height {
                buf[(marker_x, center_y)]
                    .set_symbol("▶")
                    .set_style(Style::default().fg(theme::COLOR_ENTRY));
            }
        }
        TileKind::Exit => {
            let marker_x = area.x + area.width - 1;
            if marker_x < buf.area().width && center_y < buf.area().height {
                buf[(marker_x, center_y)]
                    .set_symbol("◀")
                    .set_style(Style::default().fg(theme::COLOR_EXIT));
            }
        }
        _ => {}
    }

    if is_cursor {
        draw_cursor_border(area, buf);
    }
}

/// Draw a colored border around the cursor cell.
fn draw_cursor_border(area: Rect, buf: &mut Buffer) {
    let style = Style::default()
        .fg(theme::COLOR_CURSOR)
        .add_modifier(Modifier::BOLD);

    // Top-left corner
    let x0 = area.x;
    let y0 = area.y;
    let x1 = area.x + area.width.saturating_sub(1);
    let y1 = area.y + area.height.saturating_sub(1);

    if x0 < buf.area().width && y0 < buf.area().height {
        buf[(x0, y0)].set_symbol("┌").set_style(style);
    }
    if x1 < buf.area().width && y0 < buf.area().height {
        buf[(x1, y0)].set_symbol("┐").set_style(style);
    }
    if x0 < buf.area().width && y1 < buf.area().height {
        buf[(x0, y1)].set_symbol("└").set_style(style);
    }
    if x1 < buf.area().width && y1 < buf.area().height {
        buf[(x1, y1)].set_symbol("┘").set_style(style);
    }

    // Top and bottom edges
    for x in (x0 + 1)..x1 {
        if x < buf.area().width {
            if y0 < buf.area().height {
                buf[(x, y0)].set_symbol("─").set_style(style);
            }
            if y1 < buf.area().height {
                buf[(x, y1)].set_symbol("─").set_style(style);
            }
        }
    }

    // Left and right edges
    for y in (y0 + 1)..y1 {
        if y < buf.area().height {
            if x0 < buf.area().width {
                buf[(x0, y)].set_symbol("│").set_style(style);
            }
            if x1 < buf.area().width {
                buf[(x1, y)].set_symbol("│").set_style(style);
            }
        }
    }
}
