//! Chooses the active view and lays out the tracker screen.

mod art;
mod controls;
mod diagrams;
mod views;

#[cfg(test)]
mod tests;

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Margin, Rect, Size},
    style::{Color, Style, Stylize},
    text::Line,
    widgets::{Block, Paragraph},
};

use crate::{
    App,
    progress::{DAY_COUNT, Status},
};

use self::{
    art::{draw_gift, draw_snow},
    controls::{draw_footer, draw_opening_footer},
    views::{draw_dashboard, draw_pipeline},
};

const NIGHT: Color = Color::Rgb(8, 21, 24);
const HEADER: Color = Color::Rgb(29, 59, 54);
const SELECTION: Color = Color::Rgb(35, 67, 59);
const CRANBERRY: Color = Color::Rgb(60, 27, 38);
const BORDER: Color = Color::Rgb(72, 126, 119);
const CREAM: Color = Color::Rgb(255, 241, 214);
const GOLD: Color = Color::Rgb(255, 206, 117);
const MINT: Color = Color::Rgb(126, 221, 166);
const RED: Color = Color::Rgb(255, 136, 151);
const MUTED: Color = Color::Rgb(167, 198, 191);

pub fn fits(viewport: Size) -> bool {
    viewport.width >= 30 && viewport.height >= 10
}

pub fn render(frame: &mut Frame, app: &App) {
    let full = frame.area();
    frame.render_widget(Block::new().style(Style::new().bg(NIGHT)), full);
    if !fits(full.as_size()) {
        frame.render_widget(
            Paragraph::new("Resize to 30 × 10\nq Quit")
                .fg(CREAM)
                .centered(),
            full,
        );
        return;
    }

    let opening = app.opening_day();
    let (max_width, max_height) = if opening.is_some() {
        (44, 10)
    } else if app.pipeline {
        // Leave room for all stages and the widest README diagram below them.
        (136, 30)
    } else {
        (96, 21)
    };
    let width = (full.width - 2).min(max_width);
    let height = full.height.min(max_height);
    let content = Rect::new(
        full.x + (full.width - width) / 2,
        full.y + (full.height - height) / 2,
        width,
        height,
    );
    draw_snow(frame, full, content, app);
    if let Some(day) = opening {
        let [gift, controls] =
            Layout::vertical([Constraint::Length(8), Constraint::Length(2)]).areas(content);
        draw_gift(frame, gift, day);
        draw_opening_footer(frame, controls, day);
        return;
    }

    let wide_controls = content.width >= 60;
    let [header, _, body, footer] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(u16::from(height >= 18)),
        Constraint::Fill(1),
        Constraint::Length(if wide_controls { 3 } else { 4 }),
    ])
    .areas(content);
    draw_header(frame, header, app);
    if app.pipeline {
        draw_pipeline(frame, body, app);
    } else {
        draw_dashboard(frame, body, app);
    }
    draw_footer(frame, footer, app, wide_controls);
}

fn draw_header(frame: &mut Frame, area: Rect, app: &App) {
    frame.render_widget(Block::new().bg(HEADER), area);
    let [view, count] = Layout::horizontal([Constraint::Fill(1), Constraint::Length(14)])
        .areas(area.inner(Margin::new(1, 0)));
    let name = if app.pipeline {
        "Pipeline"
    } else {
        "Dashboard"
    };
    let mut title = Vec::new();
    if view.width >= 32 {
        title.push("Workshop tracker".fg(CREAM).bold());
        title.push("  /  ".fg(MUTED));
    }
    title.push(name.fg(GOLD).bold());
    frame.render_widget(Line::from(title), view);

    let done = app.progress.count(Status::Complete);
    frame.render_widget(
        Line::from(format!("{done}/{DAY_COUNT} complete").fg(CREAM)).right_aligned(),
        count,
    );
}

fn status_color(status: Status) -> Color {
    match status {
        Status::ToDo => MUTED,
        Status::InProgress => GOLD,
        Status::Complete => MINT,
    }
}
