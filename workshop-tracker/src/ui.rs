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
mod tests {
    use chrono::NaiveDate;
    use ratatui::{
        Terminal,
        backend::TestBackend,
        crossterm::event::{KeyCode, KeyEvent, KeyModifiers},
    };

    use crate::progress::Progress;

    use super::*;

    const BEFORE_WORKSHOP: NaiveDate = NaiveDate::from_ymd_opt(2026, 11, 30).unwrap();
    const DECEMBER_4: NaiveDate = NaiveDate::from_ymd_opt(2026, 12, 4).unwrap();

    #[test]
    fn pipeline_explains_the_selected_day_and_its_next_action() {
        let temp = tempfile::tempdir().unwrap();
        let mut progress = Progress::load(temp.path().to_path_buf()).unwrap();
        progress.set_status(0, Status::Complete).unwrap();
        progress.set_status(1, Status::InProgress).unwrap();
        let app = App::new(progress, DECEMBER_4);

        let view = dashboard(&app, 80, 24);
        assert!(view.contains("1/12 complete"), "{view}");
        assert!(view.contains("Day 04 · Today"), "{view}");
        assert!(view.contains("day-04/README.md"), "{view}");
        assert!(view.contains("cargo test -p day-04"), "{view}");
        assert!(view.contains("Space To do → In progress"), "{view}");
    }

    #[test]
    fn compact_pipeline_confirms_a_save_and_shows_the_next_status() {
        let temp = tempfile::tempdir().unwrap();
        let directory = temp.path().to_path_buf();
        let progress = Progress::load(directory.clone()).unwrap();
        let mut app = App::new(progress, BEFORE_WORKSHOP);
        let viewport = Size::new(30, 10);

        for key in [KeyCode::End, KeyCode::Enter] {
            app.handle_key(KeyEvent::new(key, KeyModifiers::NONE), viewport);
        }

        let view = dashboard(&app, viewport.width, viewport.height);
        assert!(view.contains("> 12  letters online"), "{view}");
        assert!(view.contains("Saved Day 12 · In progress"), "{view}");
        assert!(view.contains("Space In progress → Complete"), "{view}");
        assert!(view.contains("p Dashboard"), "{view}");
        assert_eq!(
            Progress::load(directory).unwrap().status(11),
            Status::InProgress
        );

        app.handle_key(KeyEvent::new(KeyCode::Up, KeyModifiers::NONE), viewport);
        let view = dashboard(&app, viewport.width, viewport.height);
        assert!(view.contains("> 11  elves reading"), "{view}");
        assert!(view.contains("Changes save automatically"), "{view}");
    }

    #[test]
    fn an_edit_from_another_window_explains_how_to_retry() {
        let temp = tempfile::tempdir().unwrap();
        let directory = temp.path().to_path_buf();
        let mut other_window = Progress::load(directory.clone()).unwrap();
        let mut app = App::new(Progress::load(directory.clone()).unwrap(), DECEMBER_4);

        other_window.set_status(3, Status::InProgress).unwrap();
        press(&mut app, KeyCode::Enter);

        let view = dashboard(&app, 80, 24);
        assert!(view.contains("Day 04 reloaded."), "{view}");
        assert!(view.contains("Press Space again"), "{view}");
        assert!(view.contains("Space In progress → Complete"), "{view}");
        assert_eq!(
            Progress::load(directory.clone()).unwrap().status(3),
            Status::InProgress
        );

        press(&mut app, KeyCode::Enter);
        assert_eq!(
            Progress::load(directory).unwrap().status(3),
            Status::Complete
        );
    }

    #[test]
    fn dashboard_shows_progress_and_checks_only_days_before_the_selection() {
        let temp = tempfile::tempdir().unwrap();
        let mut progress = Progress::load(temp.path().to_path_buf()).unwrap();
        progress.set_status(0, Status::Complete).unwrap();
        progress.set_status(1, Status::InProgress).unwrap();
        progress.set_status(3, Status::Complete).unwrap();
        let mut app = App::new(progress, BEFORE_WORKSHOP);
        press(&mut app, KeyCode::Char('p'));

        let second = dashboard(&app, 80, 24);
        assert!(second.contains("2/12 complete"));
        assert!(second.contains("Day 02"));
        assert!(second.contains("All previous days complete  Yes"));
        assert!(!second.contains("Chapter ledger"));
        assert!(!second.contains("Workshop story"));

        press(&mut app, KeyCode::Down);
        let third = dashboard(&app, 80, 24);
        assert!(third.contains("Day 03"));
        assert!(third.contains("All previous days complete  No"));

        press(&mut app, KeyCode::Up);
        press(&mut app, KeyCode::Char(' '));
        press(&mut app, KeyCode::Down);
        let updated = dashboard(&app, 80, 24);
        assert!(updated.contains("3/12 complete"));
        assert!(updated.contains("Day 03"));
        assert!(updated.contains("All previous days complete  Yes"));

        press(&mut app, KeyCode::Down);
        let fourth = dashboard(&app, 80, 24);
        assert!(fourth.contains("Day 04"));
        assert!(fourth.contains("All previous days complete  No"));
    }

    #[test]
    fn day_one_has_no_previous_days() {
        let temp = tempfile::tempdir().unwrap();
        let mut app = App::new(
            Progress::load(temp.path().to_path_buf()).unwrap(),
            BEFORE_WORKSHOP,
        );
        press(&mut app, KeyCode::Char('p'));

        let first = dashboard(&app, 80, 24);
        assert!(first.contains("0/12 complete"));
        assert!(first.contains("Day 01"));
        assert!(first.contains("All previous days complete  Yes"));
    }

    #[test]
    fn selecting_a_day_displays_its_gift() {
        let temp = tempfile::tempdir().unwrap();
        let mut app = App::new(
            Progress::load(temp.path().to_path_buf()).unwrap(),
            BEFORE_WORKSHOP,
        );
        press(&mut app, KeyCode::Char('p'));

        let first = dashboard(&app, 80, 24);
        assert!(first.contains("Partridge in a pear tree"));
        assert!(first.contains("(o>"));

        press(&mut app, KeyCode::Right);
        let second = dashboard(&app, 80, 24);
        assert!(second.contains("Two turtle doves"));
        assert!(second.contains("Day 02"));

        press(&mut app, KeyCode::End);
        let last = dashboard(&app, 80, 24);
        assert!(last.contains("Twelve drummers drumming"));
        assert!(last.contains("[=]"));
        assert!(last.contains("Day 12"));
        assert!(last.contains("0/12 complete"));
    }

    #[test]
    fn opening_shows_each_gift_then_highlights_the_calendar_day_in_pipeline() {
        let temp = tempfile::tempdir().unwrap();
        let mut progress = Progress::load(temp.path().to_path_buf()).unwrap();
        progress.set_status(0, Status::Complete).unwrap();
        progress.set_status(1, Status::Complete).unwrap();
        let mut app = App::new(progress, DECEMBER_4);
        app.snow = false;
        app.opening_frame = Some(0);

        for (day, gift) in GIFTS.iter().enumerate() {
            let scene = dashboard(&app, 30, 10);
            assert!(scene.contains(gift.name));
            assert!(scene.contains(&format!("Day {:02} of 12", day + 1)));
            assert!(scene.contains("s Snow  q Quit"));
            assert!(scene.contains("Space Skip to Pipeline"));
            for row in gift.art.iter().map(|row| row.trim_start()) {
                assert!(scene.contains(row), "art for day {}", day + 1);
            }
            for _ in 0..crate::FRAMES_PER_GIFT {
                assert_eq!(app.opening_day(), Some(day));
                app.advance_animation();
            }
        }

        assert_eq!(app.opening_day(), None);
        let pipeline = dashboard(&app, 80, 24);
        assert!(pipeline.contains("p Dashboard"), "{pipeline}");
        let buffer = render_buffer(&app, 80, 24);
        let today = style_at(&buffer, "> 04");
        assert_eq!(today.bg, Some(SELECTION));

        press(&mut app, KeyCode::Char('p'));
        let resumed = dashboard(&app, 80, 24);
        assert!(resumed.contains("2/12 complete"));
        assert!(resumed.contains("Day 04"), "{resumed}");
        assert!(resumed.contains("Four calling birds"));
        assert!(resumed.contains("All previous days complete  No"));
    }

    #[test]
    fn day_key_toggles_between_the_calendar_day_and_last_completed_day() {
        let temp = tempfile::tempdir().unwrap();
        let mut progress = Progress::load(temp.path().to_path_buf()).unwrap();
        progress.set_status(0, Status::Complete).unwrap();
        progress.set_status(1, Status::Complete).unwrap();
        let mut app = App::new(progress, DECEMBER_4);
        press(&mut app, KeyCode::Char('p'));

        let today = dashboard(&app, 80, 24);
        assert!(today.contains("Day 04"));
        assert!(today.contains("All previous days complete  No"));

        press(&mut app, KeyCode::Char('d'));
        let completed = dashboard(&app, 80, 24);
        assert!(completed.contains("Day 02"), "{completed}");
        assert!(completed.contains("2/12 complete"));
        assert!(completed.contains("All previous days complete  Yes"));

        press(&mut app, KeyCode::Char('d'));
        let today = dashboard(&app, 80, 24);
        assert!(today.contains("Day 04"), "{today}");
        assert!(today.contains("2/12 complete"));
        assert!(today.contains("All previous days complete  No"));
    }

    #[test]
    fn pipeline_day_key_uses_the_highest_completed_day_after_edits() {
        let temp = tempfile::tempdir().unwrap();
        let directory = temp.path().join("progress");
        let mut app = App::new(Progress::load(directory.clone()).unwrap(), DECEMBER_4);

        press(&mut app, KeyCode::Char('d'));
        assert_eq!(app.selected_day, 3);
        assert!(!directory.exists());

        app.progress.set_status(4, Status::Complete).unwrap();
        app.progress.set_status(0, Status::Complete).unwrap();
        press(&mut app, KeyCode::Char('d'));
        assert_eq!(app.selected_day, 4);
        let pipeline = render_buffer(&app, 30, 10);
        assert_eq!(style_at(&pipeline, "> 05").bg, Some(SELECTION));

        press(&mut app, KeyCode::Char(' '));
        assert_eq!(Progress::load(directory).unwrap().status(4), Status::ToDo);
        press(&mut app, KeyCode::Char('d'));
        assert_eq!(app.selected_day, 0);
        press(&mut app, KeyCode::Char('d'));
        assert_eq!(app.selected_day, 3);
    }

    #[test]
    fn startup_day_respects_the_workshop_dates() {
        let temp = tempfile::tempdir().unwrap();
        let directory = temp.path().to_path_buf();
        let mut progress = Progress::load(directory.clone()).unwrap();
        progress.set_status(0, Status::Complete).unwrap();

        for (month, day, expected) in [
            (11, 30, 2),
            (12, 1, 1),
            (12, 12, 12),
            (12, 13, 2),
            (1, 4, 2),
        ] {
            let date = NaiveDate::from_ymd_opt(2026, month, day).unwrap();
            let app = App::new(Progress::load(directory.clone()).unwrap(), date);
            assert_eq!(app.selected_day + 1, expected, "{date}");
        }
    }

    #[test]
    fn skip_keys_do_not_edit_progress() {
        let temp = tempfile::tempdir().unwrap();
        let progress_directory = temp.path().join("progress");
        let mut app = App::new(
            Progress::load(progress_directory.clone()).unwrap(),
            DECEMBER_4,
        );

        let compact = Size::new(30, 10);
        for skip in [KeyCode::Char(' '), KeyCode::Enter] {
            app.opening_frame = Some(0);
            assert!(!app.handle_key(KeyEvent::new(skip, KeyModifiers::NONE), compact));
            assert_eq!(app.opening_day(), None);
            assert_eq!(app.selected_day, 3);
            assert_eq!(app.progress.status(3), Status::ToDo);
            assert!(!progress_directory.exists());

            let pipeline = render_buffer(&app, compact.width, compact.height);
            let today = style_at(&pipeline, "> 04");
            assert_eq!(today.bg, Some(SELECTION));
        }
    }

    #[test]
    fn resize_view_does_not_accept_edit_keys() {
        let temp = tempfile::tempdir().unwrap();
        let directory = temp.path().join("progress");
        let mut app = App::new(Progress::load(directory.clone()).unwrap(), BEFORE_WORKSHOP);
        let small = Size::new(24, 7);
        assert!(dashboard(&app, small.width, small.height).contains("Resize to 30 × 10"));

        for key in [KeyCode::End, KeyCode::Enter, KeyCode::Char(' ')] {
            assert!(!app.handle_key(KeyEvent::new(key, KeyModifiers::NONE), small));
        }
        assert_eq!(app.selected_day, 0);
        assert!(!directory.exists());
        assert!(app.handle_key(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE), small));

        let minimum = Size::new(30, 10);
        app.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE), minimum);
        let view = dashboard(&app, minimum.width, minimum.height);
        assert!(view.contains("> 01  name and town"));
        assert!(view.contains("Space In progress → Complete"));
        assert_eq!(
            Progress::load(directory).unwrap().status(0),
            Status::InProgress
        );
    }

    #[test]
    fn resize_view_keeps_quit_visible_in_narrow_terminals() {
        let temp = tempfile::tempdir().unwrap();
        let app = App::new(
            Progress::load(temp.path().to_path_buf()).unwrap(),
            BEFORE_WORKSHOP,
        );

        for (width, height) in [(18, 7), (20, 9)] {
            let view = dashboard(&app, width, height);
            assert!(view.contains("q Quit"), "{width}×{height}:\n{view}");
            assert!(view.contains("30 × 10"), "{width}×{height}:\n{view}");
        }
    }

    #[test]
    fn snow_toggles_in_the_gutters_of_short_terminals() {
        let temp = tempfile::tempdir().unwrap();
        let mut app = App::new(
            Progress::load(temp.path().to_path_buf()).unwrap(),
            BEFORE_WORKSHOP,
        );
        app.snow_frame = 16;

        for (width, height) in [(80, 18), (30, 10)] {
            let viewport = Size::new(width, height);
            let has_flakes = |app: &App| {
                let buffer = render_buffer(app, width, height);
                (0..height).any(|y| {
                    [0, width - 1]
                        .iter()
                        .any(|&x| matches!(buffer[(x, y)].symbol(), "*" | "+" | "."))
                })
            };
            assert!(has_flakes(&app), "snow enabled at {width}×{height}");
            app.handle_key(
                KeyEvent::new(KeyCode::Char('s'), KeyModifiers::NONE),
                viewport,
            );
            assert!(!has_flakes(&app), "snow disabled at {width}×{height}");
            app.handle_key(
                KeyEvent::new(KeyCode::Char('s'), KeyModifiers::NONE),
                viewport,
            );
        }
    }

    #[test]
    fn gift_titles_fit_at_the_reviewed_widths() {
        let temp = tempfile::tempdir().unwrap();
        let mut app = App::new(
            Progress::load(temp.path().to_path_buf()).unwrap(),
            BEFORE_WORKSHOP,
        );
        press(&mut app, KeyCode::Char('p'));

        for width in [78, 32] {
            for (day, title) in [
                (2, "Two turtle doves"),
                (7, "Seven swans a-swimming"),
                (12, "Twelve drummers drumming"),
            ] {
                app.selected_day = day - 1;
                let view = dashboard(&app, width, 24);
                assert!(view.contains(title), "Day {day} title at width {width}");
            }
        }
    }

    const STAGES: [&str; 12] = [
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

    #[test]
    fn pipeline_labels_status_and_keeps_inactive_text_readable() {
        let temp = tempfile::tempdir().unwrap();
        let mut progress = Progress::load(temp.path().to_path_buf()).unwrap();
        progress.set_status(0, Status::Complete).unwrap();
        progress.set_status(1, Status::InProgress).unwrap();
        let mut app = App::new(progress, BEFORE_WORKSHOP);
        app.snow = false;

        let view = dashboard(&app, 80, 24);
        for stage in STAGES {
            assert!(view.contains(stage), "{stage} at 80x24");
        }
        assert!(
            view.lines()
                .any(|row| row.contains("name and town") && row.contains("Complete"))
        );
        assert!(
            view.lines()
                .any(|row| row.contains("Child + Gift") && row.contains("In progress"))
        );
        assert!(
            view.lines()
                .any(|row| row.contains("letters online") && row.contains("To do"))
        );

        let buffer = render_buffer(&app, 80, 24);
        let todo = style_at(&buffer, "To do");
        let focused = style_at(&buffer, "> 02");
        let marker_contrast = contrast(todo.fg.unwrap(), todo.bg.unwrap());
        let focus_contrast = contrast(focused.fg.unwrap(), focused.bg.unwrap());
        assert!(
            marker_contrast >= 4.5,
            "To do contrast was {marker_contrast:.2}:1"
        );
        assert!(
            focus_contrast >= 4.5,
            "selection contrast was {focus_contrast:.2}:1"
        );

        press(&mut app, KeyCode::Char('p'));
        let back = dashboard(&app, 80, 24);
        assert!(back.contains("1/12 complete"));
        assert!(!back.contains("letters online"));
    }

    #[test]
    fn pipeline_keeps_the_selected_day_visible_when_compact() {
        let temp = tempfile::tempdir().unwrap();
        let directory = temp.path().join("progress");
        let mut app = App::new(Progress::load(directory.clone()).unwrap(), BEFORE_WORKSHOP);
        app.snow = false;
        let minimum = Size::new(30, 10);

        app.selected_day = 8;
        let view = dashboard(&app, minimum.width, minimum.height);
        assert!(view.contains("> 09  wrapped gifts"));
        assert!(view.contains("p Dashboard"));
        let buffer = render_buffer(&app, minimum.width, minimum.height);
        let selected = style_at(&buffer, "wrapped gifts");
        assert_eq!(selected.bg, Some(SELECTION));
        assert_eq!(selected.fg, Some(CREAM));
        let marker = style_at(&buffer, "  10");
        let marker_contrast = contrast(marker.fg.unwrap(), marker.bg.unwrap());
        assert!(
            marker_contrast >= 4.5,
            "unselected Day 10 contrast was {marker_contrast:.2}:1 at 30x10"
        );

        app.handle_key(
            KeyEvent::new(KeyCode::Char(' '), KeyModifiers::NONE),
            minimum,
        );
        let view = dashboard(&app, minimum.width, minimum.height);
        assert!(view.contains("Space In progress → Complete"));
        assert_eq!(
            Progress::load(directory).unwrap().status(8),
            Status::InProgress
        );
    }

    #[test]
    fn pipeline_fits_at_the_reviewed_widths() {
        let temp = tempfile::tempdir().unwrap();
        let mut app = App::new(
            Progress::load(temp.path().to_path_buf()).unwrap(),
            BEFORE_WORKSHOP,
        );
        app.snow = false;

        for (width, height) in [(78, 24), (32, 24), (32, 10)] {
            for day in [0, 6, 11] {
                app.selected_day = day;
                let view = dashboard(&app, width, height);
                assert!(
                    view.contains(STAGES[day]),
                    "Day {} stage at {width}x{height}",
                    day + 1
                );
            }
        }
    }

    #[test]
    fn pipeline_key_waits_for_the_opening() {
        let temp = tempfile::tempdir().unwrap();
        let mut app = App::new(
            Progress::load(temp.path().to_path_buf()).unwrap(),
            BEFORE_WORKSHOP,
        );
        app.opening_frame = Some(0);

        press(&mut app, KeyCode::Char('p'));
        press(&mut app, KeyCode::Char(' '));
        let view = dashboard(&app, 80, 24);
        assert!(view.contains("p Dashboard"));
        assert!(view.contains("> 01  name and town"));
    }

    #[test]
    fn navigation_keys_stay_visible_during_save_feedback() {
        let temp = tempfile::tempdir().unwrap();
        let mut app = App::new(
            Progress::load(temp.path().to_path_buf()).unwrap(),
            BEFORE_WORKSHOP,
        );
        app.snow = false;
        let compact = Size::new(30, 10);
        let feedback = [
            || SaveFeedback::Refreshed { day: 3 },
            || SaveFeedback::Error {
                day: 3,
                message: "Permission denied".into(),
            },
        ];

        for make in feedback {
            app.pipeline = false;
            app.save_feedback = Some(make());
            let view = dashboard(&app, compact.width, compact.height);
            assert!(view.contains("p Pipeline"));
            assert!(view.contains("d Start/Done"), "{view}");

            app.handle_key(
                KeyEvent::new(KeyCode::Char('p'), KeyModifiers::NONE),
                compact,
            );
            app.handle_key(KeyEvent::new(KeyCode::Right, KeyModifiers::NONE), compact);
            let view = dashboard(&app, compact.width, compact.height);
            assert!(view.contains("p Dashboard"));
            assert!(view.contains("d Start/Done"), "{view}");
        }
    }

    #[test]
    fn save_error_keeps_its_cause_across_the_footer_breakpoint() {
        let temp = tempfile::tempdir().unwrap();
        let mut app = App::new(
            Progress::load(temp.path().to_path_buf()).unwrap(),
            BEFORE_WORKSHOP,
        );
        app.save_feedback = Some(SaveFeedback::Error {
            day: 1,
            message: "Is a directory (os error 21)".into(),
        });

        for width in [61, 62, 68, 71, 72] {
            let view = dashboard(&app, width, 24);
            assert!(
                view.contains("Couldn't save Day 01. Is a directory"),
                "{width}×24:\n{view}"
            );
            assert!(view.contains("Space To do → In progress"));
            assert!(view.contains("p Dashboard"));
        }
    }

    fn contrast(foreground: Color, background: Color) -> f64 {
        let luminance = |color: Color| {
            let Color::Rgb(red, green, blue) = color else {
                panic!("{color:?} is not an RGB color");
            };
            let channel = |value: u8| {
                let value = f64::from(value) / 255.0;
                if value <= 0.04045 {
                    value / 12.92
                } else {
                    ((value + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * channel(red) + 0.7152 * channel(green) + 0.0722 * channel(blue)
        };
        let (a, b) = (luminance(foreground), luminance(background));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    fn render_buffer(app: &App, width: u16, height: u16) -> ratatui::buffer::Buffer {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal.draw(|frame| render(frame, app)).unwrap();
        terminal.backend().buffer().clone()
    }

    fn style_at(buffer: &ratatui::buffer::Buffer, text: &str) -> Style {
        let area = buffer.area;
        for y in area.top()..area.bottom() {
            for x in area.left()..area.right() {
                let matches = text.chars().enumerate().all(|(offset, symbol)| {
                    let column = x + offset as u16;
                    column < area.right()
                        && buffer[(column, y)].symbol() == symbol.encode_utf8(&mut [0; 4])
                });
                if matches {
                    return buffer[(x, y)].style();
                }
            }
        }
        panic!("{text} is not on screen");
    }

    fn press(app: &mut App, key: KeyCode) -> bool {
        app.handle_key(KeyEvent::new(key, KeyModifiers::NONE), Size::new(80, 24))
    }

    fn dashboard(app: &App, width: u16, height: u16) -> String {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal.draw(|frame| render(frame, app)).unwrap();
        terminal
            .backend()
            .buffer()
            .content
            .chunks(usize::from(width))
            .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n")
    }
}
