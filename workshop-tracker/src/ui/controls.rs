//! Renders keyboard hints, the next status change, and save feedback.

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::Stylize,
    text::Line,
    widgets::Paragraph,
};

use crate::{App, SaveFeedback, progress::DAY_COUNT};

use super::{BORDER, CREAM, GOLD, MINT, MUTED, RED, status_color};

pub(super) fn draw_opening_footer(frame: &mut Frame, area: Rect, day: usize) {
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

pub(super) fn draw_footer(frame: &mut Frame, area: Rect, app: &App, wide: bool) {
    let github = app.progress.github_repository();
    let github_note = "PRs · --local for checklist".fg(MUTED);
    let action = match github {
        Some(repository) if repository.len() + 9 <= usize::from(area.width) => {
            Line::from(vec!["GitHub · ".fg(GOLD), repository.fg(CREAM)])
        }
        Some(_) => Line::from("GitHub PR progress".fg(GOLD)),
        None => {
            let status = app.progress.status(app.selected_day);
            let next = status.next();
            Line::from(vec![
                "Space".fg(GOLD).bold(),
                format!(" {} → ", status.label()).fg(CREAM),
                next.label().fg(status_color(next)).bold(),
            ])
        }
    };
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
        let has_error = matches!(&app.save_feedback, Some(SaveFeedback::Error { .. }));
        let separator = if has_error {
            save_note(app, rule.width)
        } else if let Some(error) = &app.github_error {
            Line::from(error.to_string().fg(GOLD))
        } else if github.is_some() {
            Line::from(github_note)
        } else {
            Line::from("─".repeat(usize::from(area.width)).fg(BORDER))
        };
        frame.render_widget(separator, rule);
        if github.is_some() {
            frame.render_widget(action, update);
        } else {
            let [edit, feedback] =
                Layout::horizontal([Constraint::Length(30), Constraint::Fill(1)]).areas(update);
            if !has_error {
                frame.render_widget(save_note(app, feedback.width), feedback);
            }
            frame.render_widget(action, edit);
        }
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
        let feedback = match github {
            Some(_) => Line::from(github_note),
            None => save_note(app, area.width),
        };
        frame.render_widget(
            Paragraph::new(vec![
                action,
                feedback,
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
        None if app.github_error.is_some() => Line::from("GitHub unavailable · Local".fg(GOLD)),
        None => Line::from("Changes save automatically".fg(MUTED)),
    }
}
