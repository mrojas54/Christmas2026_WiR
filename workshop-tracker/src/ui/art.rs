//! Draws the full gift illustrations and snowfall around the screen content.

use ratatui::{
    Frame,
    layout::{Position, Rect},
    style::{Color, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, BorderType, Paragraph},
};

use crate::{App, gifts::GIFTS};

use super::{BORDER, CRANBERRY, CREAM, GOLD, MINT, RED};

const SNOW: Color = Color::Rgb(116, 167, 177);

pub(super) fn draw_gift(frame: &mut Frame, area: Rect, day: usize) {
    let gift = &GIFTS[day];
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(RED))
        .style(Style::new().bg(CRANBERRY))
        .title(format!(" {} ", gift.name))
        .title_style(Style::new().fg(CREAM).bold());
    let inside = block.inner(area);
    frame.render_widget(block, area);

    let width = gift.art.iter().map(|row| row.len()).max().unwrap_or(0) as u16;
    let height = gift.art.len() as u16;
    let picture = Rect::new(
        inside.x + inside.width.saturating_sub(width) / 2,
        inside.y + inside.height.saturating_sub(height) / 2,
        width.min(inside.width),
        height.min(inside.height),
    );
    let base_color = if day == 4 { GOLD } else { CREAM };
    let lines = gift
        .art
        .iter()
        .map(|row| {
            Line::from_iter(row.chars().map(|symbol| {
                let color = match symbol {
                    '@' | 'A' => MINT,
                    'o' | '*' | '+' => GOLD,
                    '~' => SNOW,
                    '=' => RED,
                    _ => base_color,
                };
                Span::styled(symbol.to_string(), Style::new().fg(color))
            }))
        })
        .collect::<Vec<_>>();
    frame.render_widget(Paragraph::new(lines), picture);
}

pub(super) fn draw_snow(frame: &mut Frame, area: Rect, content: Rect, app: &App) {
    if !app.snow {
        return;
    }
    // Sample the side gutters directly when there are no rows outside the content.
    let gutter_only = area.height == content.height;
    let width = usize::from(if gutter_only {
        area.width - content.width
    } else {
        area.width
    });
    let left_gutter = usize::from(content.left() - area.left());
    let height = usize::from(area.height);
    let count = (width * height).div_ceil(105).clamp(2, 26);
    for index in 0..count {
        let (flake, color, ticks_per_row) = match index % 6 {
            0 => ("*", SNOW, 2),
            1 | 4 => ("+", BORDER, 3),
            _ => (".", BORDER, 5),
        };
        let fall = app.snow_frame / ticks_per_row;
        let y = (index * 7 + index * index * 3 + fall) % (height + 2);
        if y >= height {
            continue;
        }
        let drift = (index * 29 + index * index * 13 + fall / 4) % width;
        let x = if gutter_only && drift >= left_gutter {
            drift + usize::from(content.width)
        } else {
            drift
        };
        let point = Position::new(area.x + x as u16, area.y + y as u16);
        let beside_content =
            point.x.saturating_add(1) < content.left() || point.x > content.right();
        if gutter_only || beside_content || point.y < content.top() || point.y >= content.bottom() {
            frame
                .buffer_mut()
                .set_string(point.x, point.y, flake, Style::new().fg(color));
        }
    }
}
