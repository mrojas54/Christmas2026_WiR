use ratatui::{
    Frame,
    layout::{Constraint, Layout, Margin, Position, Rect, Size},
    style::{Color, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, BorderType, Paragraph},
};

use crate::{
    App, SaveFeedback,
    gifts::GIFTS,
    progress::{DAY_COUNT, Status},
};

const NIGHT: Color = Color::Rgb(8, 21, 24);
const PANEL: Color = Color::Rgb(16, 38, 40);
const HEADER: Color = Color::Rgb(29, 59, 54);
const SELECTION: Color = Color::Rgb(35, 67, 59);
const CRANBERRY: Color = Color::Rgb(60, 27, 38);
const BORDER: Color = Color::Rgb(72, 126, 119);
const CREAM: Color = Color::Rgb(255, 241, 214);
const GOLD: Color = Color::Rgb(255, 206, 117);
const MINT: Color = Color::Rgb(126, 221, 166);
const RED: Color = Color::Rgb(255, 136, 151);
const MUTED: Color = Color::Rgb(167, 198, 191);
const SNOW: Color = Color::Rgb(116, 167, 177);

// What each day's work produces, from the "The pipeline" diagrams in the day
// READMEs. Days 7 and 9 to 12 have no diagram: Day 7's label follows its title,
// Days 9 to 11 follow the next day's "Previously" line, and Day 12 its own intro.
const PIPELINE: [&str; DAY_COUNT] = [
    "name and town",
    "Child + Gift",
    "present",
    "loaded sleigh",
    "delivery plan",
    "manifest",
    "proper errors",
    "town report",
    "wrapped gifts",
    "sorted sacks",
    "elves reading",
    "letters online",
];
const STATUS_COLUMN: u16 = 22;
const PANEL_HEIGHT: u16 = 13;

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

fn draw_gift(frame: &mut Frame, area: Rect, day: usize) {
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

fn draw_opening_footer(frame: &mut Frame, area: Rect, day: usize) {
    let mut day = vec![format!("Day {:02} of {DAY_COUNT}", day + 1).fg(GOLD).bold()];
    let mut skip = vec!["Space".fg(GOLD).bold(), " Skip to Pipeline".fg(CREAM)];
    let secondary = [
        "  s".fg(GOLD),
        " Snow  ".fg(MUTED),
        "q".fg(GOLD),
        " Quit".fg(MUTED),
    ];
    if area.width >= 40 {
        skip.extend(secondary);
    } else {
        day.extend(secondary);
    }
    frame.render_widget(
        Paragraph::new(vec![Line::from(day), Line::from(skip)]).centered(),
        area,
    );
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

fn draw_pipeline(frame: &mut Frame, area: Rect, app: &App) {
    if area.width >= 66 && area.height >= PANEL_HEIGHT {
        let [stages, _, details] = Layout::horizontal([
            Constraint::Length(36),
            Constraint::Length(2),
            Constraint::Fill(1),
        ])
        .areas(area);
        draw_stages(frame, stages, app);
        draw_day_panel(frame, details, app, false);
    } else {
        let [stages, path] =
            Layout::vertical([Constraint::Fill(1), Constraint::Length(1)]).areas(area);
        draw_stages(frame, stages, app);
        frame.render_widget(Line::from(exercise_path(app.selected_day).fg(MUTED)), path);
    }
}

fn draw_stages(frame: &mut Frame, area: Rect, app: &App) {
    let visible = usize::from(area.height.saturating_sub(1)).min(DAY_COUNT);
    let start = app
        .selected_day
        .saturating_sub(visible / 2)
        .min(DAY_COUNT - visible);
    let end = start + visible;
    let heading = if visible == DAY_COUNT {
        format!(
            "{:<width$}Status",
            "  Day Output",
            width = usize::from(STATUS_COLUMN)
        )
    } else {
        format!("Days {:02}–{end:02} of {DAY_COUNT}", start + 1)
    };
    frame.render_widget(
        Line::from(heading.fg(MUTED)),
        Rect::new(area.x, area.y, area.width, 1),
    );
    let compact_status = area.width < STATUS_COLUMN + 11;
    for (offset, day) in (start..end).enumerate() {
        let row = Rect::new(area.x, area.y + offset as u16 + 1, area.width, 1);
        let selected = day == app.selected_day;
        let pointer = if selected { ">" } else { " " };
        let status = app.progress.status(day);
        let label = match (status, compact_status) {
            (Status::InProgress, true) => "Doing",
            (Status::Complete, true) => "Done",
            _ => status.label(),
        };
        let stage = format!("{:<14}  ", PIPELINE[day]);
        let mut stage = stage.fg(CREAM);
        if selected {
            frame.render_widget(Block::new().bg(SELECTION), row);
            stage = stage.bold();
        }
        frame.render_widget(
            Line::from(vec![
                format!("{pointer} {:02}  ", day + 1).fg(if selected { GOLD } else { MUTED }),
                stage,
                label.fg(status_color(status)),
            ]),
            row,
        );
    }
}

fn draw_day_panel(frame: &mut Frame, area: Rect, app: &App, in_dashboard: bool) {
    let area = Rect {
        height: PANEL_HEIGHT,
        ..area
    };
    let day = app.selected_day;
    let status = app.progress.status(day);
    let today = if app.calendar_start && day == app.starting_day {
        " · Today"
    } else {
        ""
    };
    let heading = if day + 1 == DAY_COUNT {
        "Project"
    } else {
        "Exercise"
    };
    let mut lines = vec![
        Line::from(format!("Day {:02}{today}", day + 1).fg(GOLD).bold()),
        Line::from(PIPELINE[day].fg(CREAM).bold()),
        Line::default(),
        Line::from(status.label().fg(status_color(status)).bold()),
        Line::default(),
        Line::from(heading.fg(MUTED)),
        Line::from(exercise_path(day).fg(CREAM)),
    ];
    if day + 1 < DAY_COUNT {
        lines.push(Line::from(
            format!("cargo test -p day-{:02}", day + 1).fg(MUTED),
        ));
    }
    let inside = area.inner(Margin::new(1, 1));
    if in_dashboard {
        lines.push(Line::default());
        lines.push(earlier_days(app, inside.width));
    }
    frame.render_widget(Block::new().bg(PANEL), area);
    frame.render_widget(Paragraph::new(lines), inside);
}

fn draw_dashboard(frame: &mut Frame, area: Rect, app: &App) {
    let day = app.selected_day;
    if area.width >= 66 && area.height >= PANEL_HEIGHT {
        let [details, _, gift] = Layout::horizontal([
            Constraint::Fill(1),
            Constraint::Length(2),
            Constraint::Length(34),
        ])
        .areas(area);
        draw_day_panel(frame, details, app, true);
        draw_gift(
            frame,
            Rect {
                height: PANEL_HEIGHT,
                ..gift
            },
            day,
        );
        return;
    }

    let [details, gift_panel] =
        Layout::vertical([Constraint::Length(3), Constraint::Fill(1)]).areas(area);
    frame.render_widget(
        Paragraph::new(vec![
            Line::from(
                format!("Day {:02} · {}", day + 1, PIPELINE[day])
                    .fg(CREAM)
                    .bold(),
            ),
            Line::from(exercise_path(day).fg(MUTED)),
            earlier_days(app, details.width),
        ]),
        details,
    );
    let gift = &GIFTS[day];
    if gift_panel.height >= 8 {
        draw_gift(
            frame,
            Rect {
                height: 8,
                ..gift_panel
            },
            day,
        );
    } else {
        frame.render_widget(
            Paragraph::new(vec![
                Line::from(gift.name.fg(CREAM)),
                Line::from(gift.miniature.fg(GOLD)),
            ])
            .centered()
            .bg(CRANBERRY),
            Rect {
                height: 2,
                ..gift_panel
            },
        );
    }
}

fn exercise_path(day: usize) -> String {
    format!("day-{:02}/README.md", day + 1)
}

fn earlier_days(app: &App, width: u16) -> Line<'static> {
    let label = if width >= 31 {
        "All previous days complete  "
    } else {
        "Earlier days complete  "
    };
    let result = if app.progress.earlier_days_complete(app.selected_day) {
        "Yes".fg(MINT).bold()
    } else {
        "No".fg(RED).bold()
    };
    Line::from(vec![label.fg(MUTED), result])
}

fn status_color(status: Status) -> Color {
    match status {
        Status::ToDo => MUTED,
        Status::InProgress => GOLD,
        Status::Complete => MINT,
    }
}

fn draw_footer(frame: &mut Frame, area: Rect, app: &App, wide: bool) {
    let status = app.progress.status(app.selected_day);
    let next = status.next();
    let action = Line::from(vec![
        "Space".fg(GOLD).bold(),
        format!(" {} → ", status.label()).fg(CREAM),
        next.label().fg(status_color(next)).bold(),
    ]);
    let other_view = if app.pipeline {
        " Dashboard"
    } else {
        " Pipeline"
    };
    let jump = match (app.calendar_start, wide) {
        (true, true) => " Today/Last complete",
        (false, true) => " Start/Last complete",
        (true, false) => " Today/Done",
        (false, false) => " Start/Done",
    };
    let controls = [
        "↑↓".fg(GOLD),
        " Day  ".fg(MUTED),
        "p".fg(GOLD),
        other_view.fg(MUTED),
    ];
    let extras = [
        "d".fg(GOLD),
        jump.fg(MUTED),
        "  s".fg(GOLD),
        " Snow".fg(MUTED),
    ];
    let quit = ["  q".fg(GOLD), " Quit".fg(MUTED)];

    if wide {
        let [rule, update, keys] = Layout::vertical([Constraint::Length(1); 3]).areas(area);
        let [edit, feedback] =
            Layout::horizontal([Constraint::Length(30), Constraint::Fill(1)]).areas(update);
        if matches!(&app.save_feedback, Some(SaveFeedback::Error { .. })) {
            frame.render_widget(save_note(app, rule.width), rule);
        } else {
            frame.render_widget(
                Line::from("─".repeat(usize::from(area.width)).fg(BORDER)),
                rule,
            );
            frame.render_widget(save_note(app, feedback.width), feedback);
        }
        frame.render_widget(action, edit);
        frame.render_widget(
            Line::from_iter(
                controls
                    .into_iter()
                    .chain(["  ".into()])
                    .chain(extras)
                    .chain(quit),
            ),
            keys,
        );
    } else {
        frame.render_widget(
            Paragraph::new(vec![
                action,
                save_note(app, area.width),
                Line::from_iter(controls.into_iter().chain(quit)),
                Line::from_iter(extras),
            ]),
            area,
        );
    }
}

fn save_note(app: &App, width: u16) -> Line<'_> {
    match &app.save_feedback {
        Some(SaveFeedback::Saved { day, status }) => {
            Line::from(format!("Saved Day {day:02} · {}", status.label()).fg(MINT))
        }
        Some(SaveFeedback::Refreshed { day }) => {
            let hint = if width >= 35 {
                " Press Space again."
            } else {
                " Try again."
            };
            Line::from(format!("Day {day:02} reloaded.{hint}").fg(GOLD))
        }
        Some(SaveFeedback::Error { day, message }) => {
            let summary = format!("Couldn't save Day {day:02}");
            let message = if width >= 40 {
                format!("{summary}. {message}")
            } else {
                summary
            };
            Line::from(message.fg(RED))
        }
        None => Line::from("Changes save automatically".fg(MUTED)),
    }
}

fn draw_snow(frame: &mut Frame, area: Rect, content: Rect, app: &App) {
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

#[cfg(test)]
mod tests;
