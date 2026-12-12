//! Renders Pipeline, Dashboard, and their shared selected-day panel.

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Margin, Rect},
    style::{Color, Stylize},
    text::Line,
    widgets::{Block, Paragraph},
};

use crate::{
    App,
    gifts::GIFTS,
    progress::{DAY_COUNT, Status},
};

use super::{
    CRANBERRY, CREAM, GOLD, MINT, MUTED, RED, SELECTION, art::draw_gift, diagrams, status_color,
};

const PANEL: Color = Color::Rgb(16, 38, 40);

// Short output labels for the overview. The selected day's README flow has
// room for the inputs and decisions that lead to its output.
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
const FULL_DIAGRAM_HEIGHT: u16 = 11;

#[derive(Clone, Copy, PartialEq, Eq)]
enum DayPanel {
    Overview,
    Diagram,
    Dashboard,
}

pub(super) fn draw_pipeline(frame: &mut Frame, area: Rect, app: &App) {
    let day = app.selected_day;
    if area.width >= 66 && area.height >= PANEL_HEIGHT {
        let (overview, diagram) = if area.height > PANEL_HEIGHT + FULL_DIAGRAM_HEIGHT {
            let [overview, _, diagram] = Layout::vertical([
                Constraint::Length(PANEL_HEIGHT),
                Constraint::Length(1),
                Constraint::Fill(1),
            ])
            .areas(area);
            (overview, Some(diagram))
        } else {
            (area, None)
        };
        let [stages, _, details] = Layout::horizontal([
            Constraint::Length(36),
            Constraint::Length(2),
            Constraint::Fill(1),
        ])
        .areas(overview);
        draw_stages(frame, stages, app);
        if let Some(diagram) = diagram {
            draw_day_panel(frame, details, app, DayPanel::Overview);
            let inside = diagram.inner(Margin::new(1, 1));
            let flow = diagrams::fitting(day, inside.width, usize::from(inside.height));
            frame.render_widget(Block::new().bg(PANEL), diagram);
            frame.render_widget(Paragraph::new(flow).fg(CREAM), inside);
        } else {
            draw_day_panel(frame, details, app, DayPanel::Diagram);
        }
    } else {
        let flow = diagrams::compact(day, area.width);
        let flow_height = flow.height() as u16;
        let flow_height = if area.height >= flow_height + 4 {
            flow_height
        } else {
            0
        };
        let [stages, path, diagram] = Layout::vertical([
            Constraint::Fill(1),
            Constraint::Length(1),
            Constraint::Length(flow_height),
        ])
        .areas(area);
        draw_stages(frame, stages, app);
        frame.render_widget(Line::from(exercise_path(day).fg(MUTED)), path);
        frame.render_widget(Paragraph::new(flow).fg(CREAM), diagram);
    }
}

pub(super) fn draw_dashboard(frame: &mut Frame, area: Rect, app: &App) {
    let day = app.selected_day;
    if area.width >= 66 && area.height >= PANEL_HEIGHT {
        let [details, _, gift] = Layout::horizontal([
            Constraint::Fill(1),
            Constraint::Length(2),
            Constraint::Length(34),
        ])
        .areas(area);
        draw_day_panel(frame, details, app, DayPanel::Dashboard);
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

fn draw_day_panel(frame: &mut Frame, area: Rect, app: &App, panel: DayPanel) {
    let area = match panel {
        DayPanel::Dashboard => Rect {
            height: PANEL_HEIGHT,
            ..area
        },
        _ => area,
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
    ];
    if panel != DayPanel::Diagram {
        lines.push(Line::default());
    }
    lines.push(Line::from(status.label().fg(status_color(status)).bold()));
    if panel != DayPanel::Diagram {
        lines.push(Line::default());
    }
    lines.extend([
        Line::from(heading.fg(MUTED)),
        Line::from(exercise_path(day).fg(CREAM)),
    ]);
    if day + 1 < DAY_COUNT {
        lines.push(Line::from(
            format!("cargo test -p day-{:02}", day + 1).fg(MUTED),
        ));
    }
    // Leave all 13 rows available for the exercise details and compact diagram.
    let vertical_margin = u16::from(panel != DayPanel::Diagram || area.height >= PANEL_HEIGHT + 2);
    let inside = area.inner(Margin::new(1, vertical_margin));
    match panel {
        DayPanel::Dashboard => {
            lines.push(Line::default());
            lines.push(earlier_days(app, inside.width));
        }
        DayPanel::Diagram => {
            let remaining = usize::from(inside.height).saturating_sub(lines.len());
            let flow = diagrams::fitting(day, inside.width, remaining);
            if remaining > flow.height() {
                lines.push(Line::default());
            }
            lines.extend(flow.lines.into_iter().map(|line| line.fg(CREAM)));
        }
        DayPanel::Overview => {}
    }
    frame.render_widget(Block::new().bg(PANEL), area);
    frame.render_widget(Paragraph::new(lines), inside);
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
