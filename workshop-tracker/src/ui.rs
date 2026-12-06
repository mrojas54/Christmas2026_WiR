use ratatui::{
    Frame,
    layout::{Constraint, Flex, Layout, Position, Rect, Size},
    style::{Color, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, BorderType, Paragraph, Wrap},
};

use crate::{
    App, SaveFeedback,
    gifts::GIFTS,
    progress::{DAY_COUNT, Status},
};

const NIGHT: Color = Color::Rgb(8, 21, 24);
const PANEL: Color = Color::Rgb(16, 38, 40);
const CRANBERRY: Color = Color::Rgb(60, 27, 38);
const BORDER: Color = Color::Rgb(72, 126, 119);
const CREAM: Color = Color::Rgb(255, 241, 214);
const GOLD: Color = Color::Rgb(255, 206, 117);
const MINT: Color = Color::Rgb(126, 221, 166);
const RED: Color = Color::Rgb(255, 136, 151);
const MUTED: Color = Color::Rgb(167, 198, 191);
const SNOW: Color = Color::Rgb(116, 167, 177);
const AHEAD: Color = Color::Rgb(110, 150, 145);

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
const STAGE_WIDTH: u16 = 20;

pub fn fits(viewport: Size) -> bool {
    viewport.width >= 30 && viewport.height >= 10
}

pub fn render(frame: &mut Frame, app: &App) {
    let full = frame.area();
    frame.render_widget(Block::new().style(Style::new().bg(NIGHT)), full);
    if !fits(full.as_size()) {
        frame.render_widget(
            Paragraph::new("Resize for progress\nq Quit")
                .fg(CREAM)
                .centered(),
            full,
        );
        return;
    }

    let opening = app.opening_day();
    let beside_progress = opening.is_none() && full.width >= 68;
    let above_progress = opening.is_none() && !beside_progress && full.height >= 19;
    let max_width = if opening.is_some() {
        44
    } else if beside_progress {
        92
    } else {
        60
    };
    let width = (full.width - 2).min(max_width);
    let height = if above_progress { 19 } else { 10 };
    let content = Rect::new(
        full.x + (full.width - width) / 2,
        full.y + (full.height - height) / 2,
        width,
        height,
    );
    draw_snow(frame, full, content, app);
    let [body, footer] =
        Layout::vertical([Constraint::Fill(1), Constraint::Length(2)]).areas(content);
    if let Some(day) = opening {
        draw_gift(frame, body, day);
        draw_opening_footer(frame, footer, day);
        return;
    }

    if app.pipeline {
        draw_pipeline(frame, body, app);
    } else if beside_progress {
        let [progress, _, gift] = Layout::horizontal([
            Constraint::Fill(1),
            Constraint::Length(1),
            Constraint::Length(30),
        ])
        .areas(body);
        draw_dashboard(frame, progress, app, None);
        draw_gift(frame, gift, app.selected_day);
    } else if above_progress {
        let [gift, _, progress] = Layout::vertical([
            Constraint::Length(8),
            Constraint::Length(1),
            Constraint::Length(8),
        ])
        .areas(body);
        draw_gift(frame, gift, app.selected_day);
        draw_dashboard(frame, progress, app, None);
    } else {
        draw_dashboard(frame, body, app, Some(GIFTS[app.selected_day].miniature));
    }
    draw_footer(frame, footer, app);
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
    let day = Line::from(format!("Day {:02} of {DAY_COUNT}", day + 1).fg(GOLD).bold());
    let keys = Line::from(vec![
        "Space".fg(GOLD),
        " Skip  ".fg(MUTED),
        "q".fg(GOLD),
        " Quit".fg(MUTED),
    ]);
    frame.render_widget(Paragraph::new(vec![day, keys]).centered(), area);
}

fn draw_dashboard(frame: &mut Frame, area: Rect, app: &App, miniature: Option<&str>) {
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(BORDER))
        .style(Style::new().bg(PANEL))
        .title(" Progress ")
        .title_style(Style::new().fg(CREAM).bold())
        .title_bottom(view_keys("Pipeline"));
    let inside = block.inner(area);
    frame.render_widget(block, area);
    let [bar, count, gift, current, prior] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(2),
    ])
    .areas(inside);

    draw_progress(frame, bar, app);
    let done = app.progress.count(Status::Complete);
    frame.render_widget(
        Line::from(format!("{done}/{DAY_COUNT} complete").fg(MUTED)).centered(),
        count,
    );
    if let Some(art) = miniature {
        frame.render_widget(Line::from(art.fg(GOLD)).centered(), gift);
    }

    let day = app.selected_day + 1;
    frame.render_widget(
        Line::from(format!("Day {day:02} of {DAY_COUNT}").fg(CREAM).bold()).centered(),
        current,
    );

    let result = if app.progress.earlier_days_complete(app.selected_day) {
        "Yes".fg(MINT).bold()
    } else {
        "No".fg(RED).bold()
    };
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            "All previous days complete  ".fg(MUTED),
            result,
        ]))
        .centered()
        .wrap(Wrap { trim: true }),
        prior,
    );
}

fn draw_progress(frame: &mut Frame, area: Rect, app: &App) {
    let segment_width = match area.width {
        49.. => 3,
        37.. => 2,
        _ => 1,
    };
    let mut meter = vec!["[".fg(MUTED)];
    for day in 0..DAY_COUNT {
        if segment_width > 1 && day > 0 {
            meter.push(Span::raw(" "));
        }
        let (symbol, color) = match app.progress.status(day) {
            Status::ToDo => (".", MUTED),
            Status::InProgress => ("+", GOLD),
            Status::Complete if day % 2 == 0 => ("#", RED),
            Status::Complete => ("#", CREAM),
        };
        let segment = symbol.repeat(segment_width).fg(color).bold();
        meter.push(if day == app.selected_day {
            segment.reversed()
        } else {
            segment
        });
    }
    meter.push("]".fg(MUTED));
    frame.render_widget(Line::from(meter).centered(), area);
}

fn draw_pipeline(frame: &mut Frame, area: Rect, app: &App) {
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(BORDER))
        .style(Style::new().bg(PANEL))
        .title(" Pipeline ")
        .title_style(Style::new().fg(CREAM).bold())
        .title_bottom(view_keys("Dashboard"));
    let inside = block.inner(area);
    frame.render_widget(block, area);

    let half = DAY_COUNT / 2;
    let (starts, length) = if inside.width >= STAGE_WIDTH * 2 + 3 {
        (vec![0, half], half)
    } else if usize::from(inside.height) >= DAY_COUNT {
        (vec![0], DAY_COUNT)
    } else {
        (vec![app.selected_day / half * half], half)
    };
    let [rows] = Layout::vertical([Constraint::Length(length as u16)])
        .flex(Flex::Center)
        .areas(inside);
    let areas = Layout::horizontal(vec![Constraint::Length(STAGE_WIDTH); starts.len()])
        .flex(Flex::Center)
        .spacing(3)
        .split(rows);
    for (start, column) in starts.into_iter().zip(areas.iter()) {
        let lines = (start..start + length)
            .map(|day| stage_line(app, day))
            .collect::<Vec<_>>();
        frame.render_widget(Paragraph::new(lines), *column);
    }
}

fn stage_line(app: &App, day: usize) -> Line<'static> {
    let selected = day == app.selected_day;
    // A stage counts as reached once its day is marked complete.
    let (marker, accent, label) = match app.progress.status(day) {
        Status::Complete => ("#", MINT, Style::new().fg(CREAM).bold()),
        Status::InProgress => ("+", GOLD, Style::new().fg(GOLD)),
        // Use a brighter background for the selected row after reversal.
        Status::ToDo if selected => (".", MUTED, Style::new().fg(MUTED)),
        Status::ToDo => (".", AHEAD, Style::new().fg(AHEAD)),
    };
    let line = Line::from(vec![
        format!("{marker}{:02}", day + 1).fg(accent).bold(),
        " ▶ ".fg(accent),
        Span::styled(PIPELINE[day], label),
    ]);
    if selected { line.reversed() } else { line }
}

// On the panel border, where save feedback in the footer cannot hide them.
fn view_keys(view: &str) -> Line<'static> {
    Line::from(vec![
        " d".fg(GOLD),
        " Today/Done ".fg(MUTED),
        "p".fg(GOLD),
        format!(" {view} ").fg(MUTED),
    ])
    .right_aligned()
}

fn draw_footer(frame: &mut Frame, area: Rect, app: &App) {
    let snow_control = ["s".fg(GOLD), " Snow".fg(MUTED)];
    let snow_fits_inline = area.width >= 36;
    let mut controls = vec![
        "←→".fg(GOLD),
        " Day  ".fg(MUTED),
        "Space".fg(GOLD),
        " Status  ".fg(MUTED),
    ];
    if snow_fits_inline {
        controls.extend(snow_control.clone());
        controls.push(Span::raw("  "));
    }
    controls.extend(["q".fg(GOLD), " Quit".fg(MUTED)]);
    let note = match &app.save_feedback {
        Some(SaveFeedback::Refreshed(day)) => {
            Line::from(format!("Day {day:02} refreshed from disk").fg(GOLD))
        }
        Some(SaveFeedback::Error(error)) => Line::from(error.as_str().fg(RED)),
        None if !snow_fits_inline => Line::from(snow_control.to_vec()),
        None => Line::default(),
    };
    frame.render_widget(
        Paragraph::new(vec![Line::from(controls), note]).centered(),
        area,
    );
}

fn draw_snow(frame: &mut Frame, area: Rect, content: Rect, app: &App) {
    if !app.snow {
        return;
    }
    let width = usize::from(area.width);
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
        let x = (index * 29 + index * index * 13 + fall / 4) % width;
        let point = Position::new(area.x + x as u16, area.y + y as u16);
        if !content.contains(point) {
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
        style::Modifier,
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
        assert!(second.contains("Day 02 of 12"));
        assert!(second.contains("All previous days complete  Yes"));
        assert!(!second.contains("Chapter ledger"));
        assert!(!second.contains("Workshop story"));

        press(&mut app, KeyCode::Down);
        let third = dashboard(&app, 80, 24);
        assert!(third.contains("Day 03 of 12"));
        assert!(third.contains("All previous days complete  No"));

        press(&mut app, KeyCode::Up);
        press(&mut app, KeyCode::Char(' '));
        press(&mut app, KeyCode::Down);
        let updated = dashboard(&app, 80, 24);
        assert!(updated.contains("3/12 complete"));
        assert!(updated.contains("Day 03 of 12"));
        assert!(updated.contains("All previous days complete  Yes"));

        press(&mut app, KeyCode::Down);
        let fourth = dashboard(&app, 80, 24);
        assert!(fourth.contains("Day 04 of 12"));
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
        assert!(first.contains("Day 01 of 12"));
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
        assert!(second.contains("Day 02 of 12"));

        press(&mut app, KeyCode::End);
        let last = dashboard(&app, 80, 24);
        assert!(last.contains("Twelve drummers drumming"));
        assert!(last.contains("[=]"));
        assert!(last.contains("Day 12 of 12"));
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
        let today = style_at(&buffer, "loaded sleigh");
        assert!(today.add_modifier.contains(Modifier::REVERSED));

        press(&mut app, KeyCode::Char('p'));
        let resumed = dashboard(&app, 80, 24);
        assert!(resumed.contains("2/12 complete"));
        assert!(resumed.contains("Day 04 of 12"), "{resumed}");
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
        assert!(today.contains("Day 04 of 12"));
        assert!(today.contains("All previous days complete  No"));

        press(&mut app, KeyCode::Char('d'));
        let completed = dashboard(&app, 80, 24);
        assert!(completed.contains("Day 02 of 12"), "{completed}");
        assert!(completed.contains("2/12 complete"));
        assert!(completed.contains("All previous days complete  Yes"));

        press(&mut app, KeyCode::Char('d'));
        let today = dashboard(&app, 80, 24);
        assert!(today.contains("Day 04 of 12"), "{today}");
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
        assert!(
            style_at(&pipeline, PIPELINE[4])
                .add_modifier
                .contains(Modifier::REVERSED)
        );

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
            let today = style_at(&pipeline, "loaded sleigh");
            assert!(today.add_modifier.contains(Modifier::REVERSED));
        }
    }

    #[test]
    fn resize_view_does_not_accept_edit_keys() {
        let temp = tempfile::tempdir().unwrap();
        let directory = temp.path().join("progress");
        let mut app = App::new(Progress::load(directory.clone()).unwrap(), BEFORE_WORKSHOP);
        let small = Size::new(24, 7);
        assert!(dashboard(&app, small.width, small.height).contains("Resize for progress"));

        for key in [KeyCode::End, KeyCode::Enter, KeyCode::Char(' ')] {
            assert!(!app.handle_key(KeyEvent::new(key, KeyModifiers::NONE), small));
        }
        assert_eq!(app.selected_day, 0);
        assert!(!directory.exists());
        assert!(app.handle_key(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE), small));

        let minimum = Size::new(30, 10);
        app.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE), minimum);
        assert!(dashboard(&app, minimum.width, minimum.height).contains("+01 ▶ name and town"));
        assert_eq!(
            Progress::load(directory).unwrap().status(0),
            Status::InProgress
        );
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
    fn pipeline_lights_completed_stages_and_fades_the_rest() {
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
        assert!(view.contains("#01"));
        assert!(view.contains("+02"));
        assert!(view.contains(".12"));

        let buffer = render_buffer(&app, 80, 24);
        let done = style_at(&buffer, "name and town");
        let doing = style_at(&buffer, "Child + Gift");
        let ahead = style_at(&buffer, "letters online");
        assert_eq!(done.fg, Some(CREAM));
        assert_eq!(doing.fg, Some(GOLD));
        let marker = style_at(&buffer, ".07");
        let marker_contrast = contrast(marker.fg.unwrap(), marker.bg.unwrap());
        assert!(
            marker_contrast >= 4.5,
            "unselected .07 contrast was {marker_contrast:.2}:1"
        );
        assert!(contrast(ahead.fg.unwrap(), PANEL) >= 4.5);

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
        assert!(view.contains(".09 ▶ wrapped gifts"));
        assert!(view.contains("p Dashboard"));
        let buffer = render_buffer(&app, minimum.width, minimum.height);
        let selected = style_at(&buffer, "wrapped gifts");
        assert!(selected.add_modifier.contains(Modifier::REVERSED));
        assert_eq!(selected.fg, Some(MUTED));
        let marker = style_at(&buffer, ".10");
        let marker_contrast = contrast(marker.fg.unwrap(), marker.bg.unwrap());
        assert!(
            marker_contrast >= 4.5,
            "unselected .10 contrast was {marker_contrast:.2}:1 at 30x10"
        );

        app.handle_key(
            KeyEvent::new(KeyCode::Char(' '), KeyModifiers::NONE),
            minimum,
        );
        let view = dashboard(&app, minimum.width, minimum.height);
        assert!(view.contains("+09 ▶ wrapped gifts"));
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
        assert!(view.contains(".01 ▶ name and town"));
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
            || SaveFeedback::Refreshed(3),
            || SaveFeedback::Error("Couldn't save Day 03. Permission denied".into()),
        ];

        for make in feedback {
            app.pipeline = false;
            app.save_feedback = Some(make());
            let view = dashboard(&app, compact.width, compact.height);
            assert!(view.contains("p Pipeline"));
            assert!(view.contains("d Today/Done"), "{view}");

            app.handle_key(
                KeyEvent::new(KeyCode::Char('p'), KeyModifiers::NONE),
                compact,
            );
            app.handle_key(KeyEvent::new(KeyCode::Right, KeyModifiers::NONE), compact);
            let view = dashboard(&app, compact.width, compact.height);
            assert!(view.contains("p Dashboard"));
            assert!(view.contains("d Today/Done"), "{view}");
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
