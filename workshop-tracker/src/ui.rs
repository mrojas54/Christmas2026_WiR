use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, BorderType, HighlightSpacing, List, ListItem, Padding, Paragraph, Wrap},
};

use crate::{
    App, SideView,
    chapters::{CHAPTERS, STORY_ARC, chapter_folder},
    progress::Status,
};

const NIGHT: Color = Color::Rgb(8, 21, 24);
const PANEL: Color = Color::Rgb(16, 38, 40);
const PINE: Color = Color::Rgb(11, 32, 32);
const CRANBERRY: Color = Color::Rgb(77, 30, 43);
const BORDER: Color = Color::Rgb(72, 126, 119);
const SELECTED: Color = Color::Rgb(36, 78, 70);
const CREAM: Color = Color::Rgb(255, 241, 214);
const GOLD: Color = Color::Rgb(255, 206, 117);
const MINT: Color = Color::Rgb(126, 221, 166);
const RED: Color = Color::Rgb(255, 136, 151);
const MUTED: Color = Color::Rgb(167, 198, 191);
const SNOW: Color = Color::Rgb(116, 167, 177);
const FROST: Color = Color::Rgb(220, 243, 250);

const CABIN: [&str; 5] = [
    r"             ___[]_",
    r"            /_____/ \",
    r"           /_____/___\",
    r"           | [=]  _  |",
    r"    ~~~~~~~|_____|_|_|~~~~~~~",
];
const CABIN_WIDTH: u16 = 33;

// Letters a through l reserve one ornament for each chapter in order.
const TREE: [&str; 9] = [
    r"          *",
    r"         /a\",
    r"        /b~c\",
    r"       /d e f\",
    r"      /~g~~~h~\",
    r"     /i  j  k  \",
    r"    /___~~l_____\",
    r"         | |",
    r"   +--+  |_|  +--+",
];
const TREE_WIDTH: u16 = 21;

pub fn render(frame: &mut Frame, app: &mut App) {
    let full = frame.area();
    frame.render_widget(Block::new().style(Style::new().bg(NIGHT)), full);
    if full.width < 32 || full.height < 12 {
        frame.render_widget(
            Paragraph::new("Workshop Rewrite\nResize for chapters\nq Quit")
                .fg(CREAM)
                .centered(),
            full,
        );
        return;
    }

    let width = full.width.saturating_sub(2).min(116);
    let height = full.height.min(34);
    let area = Rect::new(
        full.x + (full.width - width) / 2,
        full.y + (full.height - height) / 2,
        width,
        height,
    );
    let show_sidebar = width >= 76 && height >= 24;
    let [main, footer] = Layout::vertical([Constraint::Fill(1), Constraint::Length(2)]).areas(area);
    if !show_sidebar && app.side_view == SideView::Story {
        draw_story_arc(frame, main, app);
    } else {
        draw_tracker(frame, main, app, show_sidebar);
    }

    if !show_sidebar {
        let left = Rect::new(full.x, area.y, area.x - full.x, area.height);
        let right = Rect::new(
            area.right(),
            area.y,
            full.right() - area.right(),
            area.height,
        );
        draw_snow(frame, left, app);
        draw_snow(frame, right, app);
    }

    draw_footer(frame, footer, app, show_sidebar);
}

fn draw_tracker(frame: &mut Frame, area: Rect, app: &mut App, show_sidebar: bool) {
    let banner_height = if show_sidebar && area.height >= 26 {
        7
    } else {
        3
    };
    let [banner, meter, body] = Layout::vertical([
        Constraint::Length(banner_height),
        Constraint::Length(3),
        Constraint::Fill(1),
    ])
    .areas(area);
    draw_banner(frame, banner, app);
    draw_progress(frame, meter, app);

    if show_sidebar {
        let [ledger, _, sidebar] = Layout::horizontal([
            Constraint::Fill(1),
            Constraint::Length(1),
            Constraint::Length(if area.width >= 96 { 37 } else { 29 }),
        ])
        .areas(body);
        let [story, detail] =
            Layout::vertical([Constraint::Fill(1), Constraint::Length(5)]).areas(sidebar);
        draw_ledger(frame, ledger, app);
        match app.side_view {
            SideView::Illustration => draw_story_art(frame, story, app),
            SideView::Story => draw_story_arc(frame, story, app),
            SideView::Tree => draw_tree(frame, story, app),
        }
        draw_chapter(frame, detail, app);
    } else if body.height >= 9 {
        let [ledger, detail] =
            Layout::vertical([Constraint::Fill(1), Constraint::Length(4)]).areas(body);
        draw_ledger(frame, ledger, app);
        draw_chapter(frame, detail, app);
    } else {
        draw_ledger(frame, body, app);
    }
}

fn panel(title: impl Into<Line<'static>>, background: Color) -> Block<'static> {
    Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(BORDER))
        .style(Style::new().bg(background))
        .title(title)
        .title_style(Style::new().fg(CREAM).bold())
}

fn draw_banner(frame: &mut Frame, area: Rect, app: &App) {
    let banner = panel("", CRANBERRY)
        .border_style(Style::new().fg(RED))
        .padding(Padding::horizontal(1));
    let inside = banner.inner(area);
    frame.render_widget(banner, area);

    if area.height == 3 {
        draw_snow(frame, inside, app);
        let heading = Line::from(vec![
            "* ".fg(GOLD),
            "The Workshop Rewrite".fg(CREAM).bold(),
            " *".fg(GOLD),
        ]);
        frame.render_widget(heading.centered(), inside);
        return;
    }

    let [copy, sky] =
        Layout::horizontal([Constraint::Length(36), Constraint::Fill(1)]).areas(inside);
    let heading = Paragraph::new(vec![
        Line::default(),
        Line::from("W O M E N   I N   R U S T".fg(GOLD).bold()),
        Line::from("The Workshop Rewrite".fg(CREAM).bold()),
        Line::from("12 Days of Rust progress tracker".fg(CREAM)),
    ])
    .block(Block::new().padding(Padding::horizontal(2)));
    frame.render_widget(heading, copy);

    draw_snow(frame, sky, app);
    draw_art(frame, sky.right() - CABIN_WIDTH, sky.y, &CABIN, |cell| {
        let color = match cell {
            '=' => GOLD,
            '~' => SNOW,
            _ => CREAM,
        };
        (cell, color)
    });
}

fn draw_progress(frame: &mut Frame, area: Rect, app: &App) {
    let complete = app.progress.count(Status::Complete);
    let in_progress = app.progress.count(Status::InProgress);
    let segment_width = match area.width {
        94.. => 3,
        78.. => 2,
        _ => 1,
    };
    let mut meter = Vec::new();
    if area.width >= 35 {
        meter.push(" [".fg(MUTED));
        for index in 0..CHAPTERS.len() {
            if segment_width > 1 && index > 0 {
                meter.push(Span::raw(" "));
            }
            let (symbol, color) = match app.progress.status(index) {
                Status::ToDo => (".", MUTED),
                Status::InProgress => ("+", GOLD),
                Status::Complete if index % 2 == 0 => ("#", RED),
                Status::Complete => ("#", CREAM),
            };
            meter.push(symbol.repeat(segment_width).fg(color).bold());
        }
        meter.push("] ".fg(MUTED));
    }
    meter.push(
        format!(" {complete}/{} complete", CHAPTERS.len())
            .fg(CREAM)
            .bold(),
    );
    if area.width >= 54 {
        let caption = if complete == CHAPTERS.len() {
            "  ·  Sleigh ready!".to_string().fg(GOLD)
        } else {
            format!("  ·  {in_progress} in progress").fg(MUTED)
        };
        meter.push(caption);
    }
    frame.render_widget(
        Paragraph::new(Line::from(meter)).block(panel(" Delivery progress ", PANEL)),
        area,
    );
}

fn draw_ledger(frame: &mut Frame, area: Rect, app: &mut App) {
    let entries = CHAPTERS.iter().enumerate().map(|(index, chapter)| {
        let status = app.progress.status(index);
        let mark = match status {
            Status::ToDo => "[ ]",
            Status::InProgress => "[~]",
            Status::Complete => "[x]",
        };
        ListItem::new(Line::from(vec![
            format!("{:02} ", index + 1).fg(MUTED),
            mark.fg(status_color(status)).bold(),
            "  ".into(),
            chapter.title.fg(CREAM),
        ]))
    });
    let ledger = List::new(entries)
        .block(panel(" Chapter ledger ", PANEL))
        .highlight_symbol("> ")
        .highlight_spacing(HighlightSpacing::Always)
        .highlight_style(Style::new().fg(GOLD).bg(SELECTED).bold());
    frame.render_stateful_widget(ledger, area, &mut app.ledger);
}

fn draw_chapter(frame: &mut Frame, area: Rect, app: &App) {
    let index = app.selected();
    let status = app.progress.status(index);
    let label = match status {
        Status::ToDo => "To do",
        Status::InProgress => "In progress",
        Status::Complete => "Complete",
    };
    let detail = panel(format!(" Day {:02} / {label} ", index + 1), PANEL)
        .title_style(Style::new().fg(status_color(status)).bold())
        .padding(Padding::horizontal(1));
    let inside = detail.inner(area);
    frame.render_widget(detail, area);

    let [topic, path] =
        Layout::vertical([Constraint::Fill(1), Constraint::Length(1)]).areas(inside);
    frame.render_widget(
        Paragraph::new(CHAPTERS[index].topic)
            .fg(CREAM)
            .wrap(Wrap { trim: true }),
        topic,
    );
    frame.render_widget(
        Line::from(format!("{}/README.md", chapter_folder(index)).fg(MUTED)),
        path,
    );
}

fn draw_story_art(frame: &mut Frame, area: Rect, app: &App) {
    let day = app.selected() + 1;
    let chapter = &CHAPTERS[app.selected()];
    let act_title = STORY_ARC
        .iter()
        .find(|act| act.days.contains(&day))
        .map_or("", |act| act.title);
    let story = panel(" Workshop story ", PINE);
    let inside = story.inner(area);
    frame.render_widget(story, area);
    let [act, sky, caption] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Fill(1),
        Constraint::Length(1),
    ])
    .areas(inside);
    frame.render_widget(Line::from(act_title.fg(MUTED)).centered(), act);
    frame.render_widget(
        Line::from(chapter.caption.fg(GOLD).bold()).centered(),
        caption,
    );

    draw_snow(frame, sky, app);
    let art_width = chapter.art.iter().map(|row| row.len()).max().unwrap_or(0) as u16;
    let art_x = sky.x + (sky.width - art_width) / 2;
    let art_y = sky.y + (sky.height - chapter.art.len() as u16) / 2;
    draw_art(frame, art_x, art_y, chapter.art, |symbol| {
        let color = match symbol {
            'A'..='Z' | '0'..='9' | '*' => GOLD,
            '+' | '?' | '!' => RED,
            '[' | ']' | '=' | '~' => MINT,
            _ => CREAM,
        };
        (symbol, color)
    });
}

fn draw_story_arc(frame: &mut Frame, area: Rect, app: &App) {
    let day = app.selected() + 1;
    let story = panel(format!(" Story arc / Day {day:02} "), PINE).padding(Padding::horizontal(1));
    let inside = story.inner(area);
    frame.render_widget(story, area);

    let [arc, _, summary] = Layout::vertical([
        Constraint::Length(STORY_ARC.len() as u16),
        Constraint::Length(u16::from(inside.height >= 9)),
        Constraint::Fill(1),
    ])
    .areas(inside);
    let stages = STORY_ARC
        .iter()
        .map(|act| {
            let active = act.days.contains(&day);
            let leading = if active { ">" } else { " " };
            let first = act.days.start();
            let last = act.days.end();
            let days = if first == last {
                format!("   {last:02}")
            } else {
                format!("{first:02}-{last:02}")
            };
            let line = Line::from(format!("{leading} {days}  {}", act.title));
            if active {
                line.fg(GOLD).bold()
            } else {
                line.fg(MUTED)
            }
        })
        .collect::<Vec<_>>();
    frame.render_widget(Paragraph::new(stages), arc);
    frame.render_widget(
        Paragraph::new(CHAPTERS[app.selected()].story)
            .fg(CREAM)
            .wrap(Wrap { trim: true }),
        summary,
    );
}

fn draw_tree(frame: &mut Frame, area: Rect, app: &App) {
    let tree = panel(" Workshop tree ", PINE);
    let sky = tree.inner(area);
    frame.render_widget(tree, area);

    let tree_x = sky.x + (sky.width - TREE_WIDTH) / 2;
    let tree_y = sky.y + (sky.height - TREE.len() as u16) / 2;
    let complete = app.progress.count(Status::Complete) == CHAPTERS.len();

    draw_snow(frame, sky, app);
    draw_art(frame, tree_x, tree_y, &TREE, |cell| match cell {
        'a'..='l' => {
            let index = (cell as u8 - b'a') as usize;
            match app.progress.status(index) {
                Status::ToDo => ('.', MUTED),
                Status::InProgress => ('+', GOLD),
                Status::Complete => ('o', [RED, GOLD, CREAM][index % 3]),
            }
        }
        '*' if complete => (cell, GOLD),
        '*' => (cell, SNOW),
        '~' => (cell, GOLD),
        '+' | '-' => (cell, RED),
        _ => (cell, MINT),
    });
}

fn draw_snow(frame: &mut Frame, sky: Rect, app: &App) {
    if !app.snow || sky.width == 0 || sky.height == 0 {
        return;
    }
    let width = usize::from(sky.width);
    let height = usize::from(sky.height);
    let count = (width * height).div_ceil(17).clamp(2, 42);
    for index in 0..count {
        let (flake, color, ticks_per_row) = match index % 6 {
            0 => ("*", FROST, 2),
            1 | 4 => ("+", SNOW, 3),
            _ => (".", BORDER, 5),
        };
        let fall = app.snow_frame / ticks_per_row;
        // Stagger the starts and let each flake drift as it falls.
        let y = (index * 7 + index * index * 3 + usize::from(sky.x) + fall) % (height + 2);
        if y >= height {
            continue;
        }
        let x = (index * 29 + index * index * 13 + fall / 4) % width;
        frame.buffer_mut().set_string(
            sky.x + x as u16,
            sky.y + y as u16,
            flake,
            Style::new().fg(color),
        );
    }
}

fn draw_art(
    frame: &mut Frame,
    x: u16,
    y: u16,
    art: &[&str],
    style: impl Fn(char) -> (char, Color),
) {
    for (row, line) in art.iter().enumerate() {
        // Keep the sky outside the drawing and cover any flakes behind it.
        let drawing = line.trim_start_matches(' ');
        let indent = (line.len() - drawing.len()) as u16;
        for (column, cell) in drawing.chars().enumerate() {
            let (symbol, color) = style(cell);
            frame.buffer_mut().set_string(
                x + indent + column as u16,
                y + row as u16,
                symbol.encode_utf8(&mut [0; 4]),
                Style::new().fg(color),
            );
        }
    }
}

fn draw_footer(frame: &mut Frame, area: Rect, app: &App, show_sidebar: bool) {
    let compact_story = !show_sidebar && app.side_view == SideView::Story;
    let mut controls = vec![
        (if show_sidebar {
            "↑↓ / j k"
        } else {
            "↑↓"
        })
        .fg(GOLD),
        " Move  ".fg(MUTED),
    ];
    if !compact_story {
        controls.extend(["Space".fg(GOLD), " Status  ".fg(MUTED)]);
    }
    let snow_control = [
        "s".fg(GOLD),
        (if app.snow { " Snow on" } else { " Snow off" }).fg(MUTED),
    ];
    let snow_fits_inline = area.width >= 42;
    if snow_fits_inline {
        controls.extend(snow_control.clone());
        controls.push(Span::raw("  "));
    }
    controls.push("q".fg(GOLD));
    controls.push(" Quit".fg(MUTED));
    let note = if let Some(message) = app.save_error.as_deref() {
        Line::from(message.fg(RED))
    } else {
        let story_label = match (app.side_view, show_sidebar) {
            (SideView::Story, false) => " Back to ledger",
            (SideView::Story, true) => " Story art",
            _ => " Story text",
        };
        let mut views = vec!["t".fg(GOLD), story_label.fg(MUTED)];
        if show_sidebar {
            let tree_label = if app.side_view == SideView::Tree {
                " Story art"
            } else {
                " Tree"
            };
            views.extend([Span::raw("  "), "p".fg(GOLD), tree_label.fg(MUTED)]);
        }
        if !snow_fits_inline {
            views.push(Span::raw("  "));
            views.extend(snow_control);
        }
        Line::from(views)
    };
    frame.render_widget(
        Paragraph::new(vec![Line::from(controls), note]).centered(),
        area,
    );
}

fn status_color(status: Status) -> Color {
    match status {
        Status::ToDo => MUTED,
        Status::InProgress => GOLD,
        Status::Complete => MINT,
    }
}

#[cfg(test)]
mod tests {
    use ratatui::{
        Terminal,
        backend::TestBackend,
        crossterm::event::{KeyCode, KeyEvent, KeyModifiers},
    };

    use crate::progress::Progress;

    use super::*;

    #[test]
    fn keyboard_edits_reach_the_ledger_meter_and_ornament() {
        let temp = tempfile::tempdir().unwrap();
        let directory = temp.path().to_path_buf();
        let mut app = App::new(Progress::load(directory.clone()).unwrap());
        app.snow = false;
        app.handle_key(KeyEvent::new(KeyCode::Char('p'), KeyModifiers::NONE));

        assert!(dashboard(&mut app, 80, 24).contains("0/12 complete"));
        app.handle_key(KeyEvent::new(KeyCode::Char(' '), KeyModifiers::NONE));
        let in_progress = dashboard(&mut app, 80, 24);
        assert!(in_progress.contains("> 01 [~]  Dear Santa"));
        assert!(in_progress.contains("1 in progress"));
        assert!(in_progress.contains(r"/+\"));

        app.handle_key(KeyEvent::new(KeyCode::Char(' '), KeyModifiers::NONE));
        let complete = dashboard(&mut app, 80, 24);
        assert!(complete.contains("> 01 [x]  Dear Santa"));
        assert!(complete.contains("1/12 complete"));
        assert!(complete.contains(r"/o\"));

        let mut reopened = App::new(Progress::load(directory).unwrap());
        let resumed = dashboard(&mut reopened, 80, 24);
        assert!(resumed.contains("01 [x]  Dear Santa"));
        assert!(resumed.contains("> 02 [ ]  Nice, Naughty, and It's Complicated"));
    }

    #[test]
    fn compact_layout_preserves_selection_and_tiny_layout_fits_its_hint() {
        let temp = tempfile::tempdir().unwrap();
        let mut app = App::new(Progress::load(temp.path().to_path_buf()).unwrap());
        app.handle_key(KeyEvent::new(KeyCode::End, KeyModifiers::NONE));

        let compact = dashboard(&mut app, 44, 17);
        assert!(compact.contains("> 12 [ ]  Christmas Eve"));
        assert!(compact.contains("day-12/README.md"));

        let tiny = dashboard(&mut app, 24, 7);
        assert!(tiny.contains("Resize for chapters"));
        assert!(tiny.contains("q Quit"));
    }

    #[test]
    fn snow_falls_past_the_compact_ledger_and_can_be_hidden() {
        let temp = tempfile::tempdir().unwrap();
        let mut app = App::new(Progress::load(temp.path().to_path_buf()).unwrap());

        let initial = dashboard(&mut app, 44, 17);
        let flakes = left_edge_flakes(&initial);
        assert!(!flakes.is_empty());
        assert!(initial.contains("Snow on"));

        app.snow_frame += 2;
        let later = left_edge_flakes(&dashboard(&mut app, 44, 17));
        assert_ne!(flakes, later);
        assert!(
            flakes
                .iter()
                .any(|&(row, flake)| later.contains(&(row + 1, flake)))
        );

        app.handle_key(KeyEvent::new(KeyCode::Char('s'), KeyModifiers::NONE));
        let paused = dashboard(&mut app, 44, 17);
        assert!(paused.contains("Snow off"));
        assert!(left_edge_flakes(&paused).is_empty());
        app.snow_frame += 8;
        assert_eq!(dashboard(&mut app, 44, 17), paused);
    }

    #[test]
    fn snow_animates_the_cabin_banner() {
        let temp = tempfile::tempdir().unwrap();
        let mut app = App::new(Progress::load(temp.path().to_path_buf()).unwrap());

        let initial = dashboard(&mut app, 110, 32);
        app.snow_frame += 6;
        let later = dashboard(&mut app, 110, 32);
        assert_ne!(
            initial.lines().take(7).collect::<Vec<_>>(),
            later.lines().take(7).collect::<Vec<_>>()
        );
        for screen in [initial, later] {
            assert!(screen.contains("12 Days of Rust progress tracker"));
            assert!(screen.contains("| [=]  _  |"));
        }
    }

    #[test]
    fn falling_flakes_leave_the_tree_ornaments_readable() {
        let temp = tempfile::tempdir().unwrap();
        let mut progress = Progress::load(temp.path().to_path_buf()).unwrap();
        progress.set_status(3, Status::Complete).unwrap();
        progress.set_status(4, Status::InProgress).unwrap();
        let mut app = App::new(progress);
        app.handle_key(KeyEvent::new(KeyCode::Char('p'), KeyModifiers::NONE));

        for tick in 0..24 {
            app.snow_frame = tick;
            let screen = dashboard(&mut app, 78, 24);
            assert!(screen.contains(r"/o + .\"), "tree changed on frame {tick}");
        }
    }

    #[test]
    fn sidebar_follows_the_selected_chapter_in_art_and_text() {
        let temp = tempfile::tempdir().unwrap();
        let mut app = App::new(Progress::load(temp.path().to_path_buf()).unwrap());

        let initial = dashboard(&mut app, 78, 24);
        assert!(initial.contains("Workshop story"));
        assert!(initial.contains("| cocoa |)"));

        app.handle_key(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE));
        let next = dashboard(&mut app, 78, 24);
        assert!(next.contains("IT'S COMPLICATED"));

        app.handle_key(KeyEvent::new(KeyCode::Char('t'), KeyModifiers::NONE));
        let second_chapter = dashboard(&mut app, 78, 24);
        assert!(second_chapter.contains("Story arc / Day 02"));
        assert!(second_chapter.contains("> 01-03  Rebuild the book"));
        assert!(second_chapter.contains("It's Complicated."));

        app.handle_key(KeyEvent::new(KeyCode::End, KeyModifiers::NONE));
        let finale = dashboard(&mut app, 78, 24);
        assert!(finale.contains("Story arc / Day 12"));
        assert!(finale.contains(">    12  Christmas Eve"));
        assert!(finale.contains("midnight."));

        app.handle_key(KeyEvent::new(KeyCode::Char('t'), KeyModifiers::NONE));
        assert!(dashboard(&mut app, 78, 24).contains("Midnight departure"));
    }

    #[test]
    fn compact_story_view_keeps_the_chapter_selection_when_returning_to_the_ledger() {
        let temp = tempfile::tempdir().unwrap();
        let mut app = App::new(Progress::load(temp.path().to_path_buf()).unwrap());
        app.handle_key(KeyEvent::new(KeyCode::End, KeyModifiers::NONE));

        app.handle_key(KeyEvent::new(KeyCode::Char('t'), KeyModifiers::NONE));
        let finale = dashboard(&mut app, 44, 17);
        assert!(finale.contains("Story arc / Day 12"));
        assert!(finale.contains("midnight."));

        app.handle_key(KeyEvent::new(KeyCode::Up, KeyModifiers::NONE));
        let tally = dashboard(&mut app, 44, 17);
        assert!(tally.contains("Story arc / Day 11"));
        assert!(tally.contains("chalk"));

        app.handle_key(KeyEvent::new(KeyCode::Char('t'), KeyModifiers::NONE));
        assert!(dashboard(&mut app, 44, 17).contains("> 11 [ ]  All Elves on Deck"));
    }

    #[test]
    fn every_chapters_art_and_story_fit_at_the_minimum_sizes() {
        let temp = tempfile::tempdir().unwrap();
        let mut app = App::new(Progress::load(temp.path().to_path_buf()).unwrap());

        for (index, chapter) in CHAPTERS.iter().enumerate() {
            app.ledger.select(Some(index));
            app.side_view = SideView::Illustration;
            let illustration = dashboard(&mut app, 78, 24);
            assert!(illustration.contains(chapter.caption));
            for row in chapter.art {
                assert!(
                    illustration.contains(row.trim_start()),
                    "art for day {}",
                    index + 1
                );
            }

            app.side_view = SideView::Story;
            let ending = chapter.story.split_whitespace().last().unwrap();
            for (width, height) in [(78, 24), (32, 12)] {
                let text = dashboard(&mut app, width, height);
                assert!(
                    text.contains(ending),
                    "story for day {} at {width}x{height}",
                    index + 1
                );
            }
        }
    }

    #[test]
    fn dashboard_shows_progress_and_checks_only_days_before_the_selection() {
        let temp = tempfile::tempdir().unwrap();
        let mut progress = Progress::load(temp.path().to_path_buf()).unwrap();
        progress.set_status(0, Status::Complete).unwrap();
        progress.set_status(1, Status::InProgress).unwrap();
        progress.set_status(3, Status::Complete).unwrap();
        let mut app = App::new(progress);

        let second = dashboard(&mut app, 80, 24);
        assert!(second.contains("2/12 complete"));
        assert!(second.contains("Day 02 of 12"));
        assert!(second.contains("All previous days complete  Yes"));
        assert!(!second.contains("Chapter ledger"));
        assert!(!second.contains("Workshop story"));

        app.handle_key(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE));
        let third = dashboard(&mut app, 80, 24);
        assert!(third.contains("Day 03 of 12"));
        assert!(third.contains("All previous days complete  No"));

        app.handle_key(KeyEvent::new(KeyCode::Up, KeyModifiers::NONE));
        app.handle_key(KeyEvent::new(KeyCode::Char(' '), KeyModifiers::NONE));
        app.handle_key(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE));
        let updated = dashboard(&mut app, 80, 24);
        assert!(updated.contains("3/12 complete"));
        assert!(updated.contains("Day 03 of 12"));
        assert!(updated.contains("All previous days complete  Yes"));

        app.handle_key(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE));
        let fourth = dashboard(&mut app, 80, 24);
        assert!(fourth.contains("Day 04 of 12"));
        assert!(fourth.contains("All previous days complete  No"));
    }

    #[test]
    fn day_one_has_no_previous_days() {
        let temp = tempfile::tempdir().unwrap();
        let mut app = App::new(Progress::load(temp.path().to_path_buf()).unwrap());

        let first = dashboard(&mut app, 80, 24);
        assert!(first.contains("0/12 complete"));
        assert!(first.contains("Day 01 of 12"));
        assert!(first.contains("All previous days complete  Yes"));
    }

    fn left_edge_flakes(screen: &str) -> Vec<(usize, char)> {
        screen
            .lines()
            .enumerate()
            .filter_map(|(row, line)| {
                let flake = line.chars().next()?;
                matches!(flake, '.' | '+' | '*').then_some((row, flake))
            })
            .collect()
    }

    fn dashboard(app: &mut App, width: u16, height: u16) -> String {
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
