use chrono::NaiveDate;
use ratatui::{
    Terminal,
    backend::TestBackend,
    buffer::Buffer,
    crossterm::event::{KeyCode, KeyEvent, KeyModifiers},
    layout::Size,
    style::{Color, Style},
};

use crate::{
    App, SaveFeedback,
    gifts::GIFTS,
    progress::{Progress, Status},
};

use super::{CREAM, SELECTION, render};

const BEFORE_WORKSHOP: NaiveDate = NaiveDate::from_ymd_opt(2026, 11, 30).unwrap();
const DECEMBER_4: NaiveDate = NaiveDate::from_ymd_opt(2026, 12, 4).unwrap();

#[test]
fn pipeline_explains_the_selected_day_and_its_next_action() {
    let temp = tempfile::tempdir().unwrap();
    let mut progress = Progress::load(temp.path().to_path_buf()).unwrap();
    progress.set_status(0, Status::Complete).unwrap();
    progress.set_status(1, Status::InProgress).unwrap();
    let app = App::new(progress, DECEMBER_4);

    let view = screen_text(&app, 80, 24);
    assert!(view.contains("1/12 complete"), "{view}");
    assert!(view.contains("Day 04 · Today"), "{view}");
    assert!(view.contains("day-04/README.md"), "{view}");
    assert!(view.contains("cargo test -p day-04"), "{view}");
    assert!(view.contains("Space To do → In progress"), "{view}");
}

#[test]
fn pipeline_shows_the_selected_lessons_readme_diagram() {
    let temp = tempfile::tempdir().unwrap();
    let mut app = App::new(
        Progress::load(temp.path().to_path_buf()).unwrap(),
        DECEMBER_4,
    );
    app.snow = false;

    let sorting = screen_text(&app, 137, 39);
    assert!(
        sorting.contains("sorted, heaviest first ──▶ loaded sleigh"),
        "{sorting}"
    );
    assert!(sorting.contains("└──▶ left for the next trip"), "{sorting}");
    assert!(sorting.contains("12  letters online"), "{sorting}");

    for _ in 0..4 {
        press(&mut app, KeyCode::Down);
    }
    let towns = screen_text(&app, 137, 39);
    assert!(
        towns.contains("manifest ──Day 8──▶ town report (JSON)"),
        "{towns}"
    );
    assert!(
        towns.contains("Bury:    1 chimney, 1 front door"),
        "{towns}"
    );
    assert!(!towns.contains("left for the next trip"), "{towns}");
    assert!(towns.contains("cargo test -p day-08"), "{towns}");

    press(&mut app, KeyCode::End);
    let project = screen_text(&app, 137, 39);
    assert!(project.contains("Arc<Mutex<Workshop>>"), "{project}");
    assert!(project.contains("workshop manifest"), "{project}");
    assert!(project.contains("day-12/README.md"), "{project}");
}

#[test]
fn wide_pipeline_renders_every_readme_diagram_in_full() {
    let temp = tempfile::tempdir().unwrap();
    let mut app = App::new(
        Progress::load(temp.path().to_path_buf()).unwrap(),
        BEFORE_WORKSHOP,
    );
    app.snow = false;

    for day in 0..STAGES.len() {
        app.selected_day = day;
        let diagram = super::diagrams::readme_diagram(day)
            .unwrap_or_else(|| panic!("Day {} needs a README diagram", day + 1));
        // At 136 columns the tracker and the lower panel each add one cell of padding.
        let screen = screen_text(&app, 136, 30);
        let rendered = screen
            .lines()
            .map(str::trim_end)
            .collect::<Vec<_>>()
            .join("\n");
        let expected = diagram
            .lines()
            .map(|line| format!("  {line}"))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(rendered.contains(&expected), "Day {}:\n{rendered}", day + 1);
    }
}

#[test]
fn short_pipeline_uses_the_full_error_diagram_when_it_fits() {
    let temp = tempfile::tempdir().unwrap();
    let mut app = App::new(
        Progress::load(temp.path().to_path_buf()).unwrap(),
        BEFORE_WORKSHOP,
    );
    app.selected_day = 6;
    let view = screen_text(&app, 136, 13);
    assert!(view.contains("> 07  proper errors"), "{view}");
    assert!(view.contains("day-07/README.md"), "{view}");
    for line in super::diagrams::readme_diagram(6).unwrap().lines() {
        assert!(view.contains(line), "Missing {line} in:\n{view}");
    }
}

#[test]
fn short_pipeline_keeps_the_transition_when_switching_from_day_8_to_9() {
    let temp = tempfile::tempdir().unwrap();
    let mut app = App::new(
        Progress::load(temp.path().to_path_buf()).unwrap(),
        BEFORE_WORKSHOP,
    );
    app.selected_day = 7;
    let towns = screen_text(&app, 30, 13);
    assert!(towns.contains("──Day 8──▶ count by town"), "{towns}");
    assert!(towns.contains("chimney / door / check"), "{towns}");

    press(&mut app, KeyCode::Down);
    let gifts = screen_text(&app, 30, 13);
    for detail in [
        "> 09  wrapped gifts",
        "day-09/README.md",
        "──Day 2──▶ Gift",
        "──Day 9──▶ Wrappable",
        "q Quit",
    ] {
        assert!(gifts.contains(detail), "Missing {detail} in:\n{gifts}");
    }
}

#[test]
fn pipeline_labels_the_selected_step_at_every_diagram_size() {
    let temp = tempfile::tempdir().unwrap();
    let mut app = App::new(
        Progress::load(temp.path().to_path_buf()).unwrap(),
        BEFORE_WORKSHOP,
    );
    app.snow = false;

    for day in 1..=STAGES.len() {
        app.selected_day = day - 1;
        for (width, height) in [
            (237, 62),
            (96, 30),
            (68, 18),
            (30, 18),
            (136, 13),
            (30, 13),
            (30, 11),
        ] {
            let view = screen_text(&app, width, height);
            assert!(view.contains(&format!("> {day:02}  ")), "{view}");
            assert!(view.contains(&format!("day-{day:02}/README.md")), "{view}");
            assert!(view.contains(&format!("──Day {day}──▶")), "{view}");
        }
    }
}

#[test]
fn lower_panel_keeps_the_input_and_day_arrow_on_the_same_line() {
    let temp = tempfile::tempdir().unwrap();
    let mut app = App::new(
        Progress::load(temp.path().to_path_buf()).unwrap(),
        BEFORE_WORKSHOP,
    );
    app.snow = false;
    let inputs = [
        "letter",
        "name and town",
        "Child + Gift",
        "present",
        "loaded sleigh",
        "loaded sleigh",
        "manifest",
        "manifest",
        "Gift",
        "wrapped gifts",
        "whole letters",
        "form",
    ];

    for (index, input) in inputs.into_iter().enumerate() {
        app.selected_day = index;
        let arrow = format!("──Day {}──▶", index + 1);
        for width in [68, 96, 136] {
            let screen = screen_text(&app, width, 30);
            let transition = screen.lines().find_map(|line| line.split_once(&arrow));
            let (before, after) =
                transition.unwrap_or_else(|| panic!("Missing {arrow} at {width} columns"));
            assert!(
                before.contains(input),
                "Expected {input} before {arrow}:\n{screen}"
            );
            assert!(!after.trim().is_empty(), "No step after {arrow}:\n{screen}");
        }
    }
}

#[test]
fn day_11_workers_find_the_town_before_updating_the_tally() {
    let temp = tempfile::tempdir().unwrap();
    let mut app = App::new(
        Progress::load(temp.path().to_path_buf()).unwrap(),
        BEFORE_WORKSHOP,
    );
    app.selected_day = 10;
    for (width, height) in [(136, 30), (68, 18)] {
        let view = screen_text(&app, width, height);
        let mut flow = view.as_str();
        for step in [
            "whole letters",
            "──Day 11──▶ elf threads",
            "town or Unknown",
            "shared tally",
        ] {
            let (_, rest) = flow
                .split_once(step)
                .unwrap_or_else(|| panic!("Expected {step} next in:\n{view}"));
            flow = rest;
        }
    }
}

#[test]
fn pipeline_keeps_the_address_branches_readable_in_a_standard_terminal() {
    let temp = tempfile::tempdir().unwrap();
    let mut app = App::new(
        Progress::load(temp.path().to_path_buf()).unwrap(),
        DECEMBER_4,
    );
    app.snow = false;
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Down);

    let manifest = screen_text(&app, 80, 24);
    for detail in [
        "book?",
        "child's letter?",
        "check list",
        "+ reason",
        "cargo test -p day-06",
    ] {
        assert!(
            manifest.contains(detail),
            "{detail} missing from:\n{manifest}"
        );
    }
    for stage in STAGES {
        assert!(
            manifest.contains(stage),
            "{stage} missing from:\n{manifest}"
        );
    }

    press(&mut app, KeyCode::Down);
    let errors = screen_text(&app, 60, 20);
    for detail in [
        "bad pattern",
        "read by hand",
        "ask family",
        "day-07/README.md",
    ] {
        assert!(errors.contains(detail), "{detail} missing from:\n{errors}");
    }
}

#[test]
fn compact_flows_keep_their_last_step_across_the_padding_threshold() {
    let temp = tempfile::tempdir().unwrap();
    let mut app = App::new(
        Progress::load(temp.path().to_path_buf()).unwrap(),
        BEFORE_WORKSHOP,
    );
    app.snow = false;
    let last_steps = [
        "clean name and town",
        "└──▶ JSON",
        "sleigh ──▶ dispatch",
        "└──▶ next trip",
        "plan (JSON)",
        "+ reason",
        "ask family",
        "chimney / door / check",
        "──▶ sleigh",
        "borrowed name, town",
        "gifts ──▶ async wrapping",
        "Elf CLI ↔ server API",
    ];

    for (index, step) in last_steps.into_iter().enumerate() {
        let day = index + 1;
        for height in [18, 19, 20] {
            let view = screen_text(&app, 68, height);
            assert!(view.contains(&format!("> {day:02}")), "{view}");
            assert!(view.contains(step), "Day {day} is missing {step}:\n{view}");
        }
        press(&mut app, KeyCode::Down);
    }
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

    let view = screen_text(&app, viewport.width, viewport.height);
    assert!(view.contains("> 12  letters online"), "{view}");
    assert!(view.contains("Saved Day 12 · In progress"), "{view}");
    assert!(view.contains("Space In progress → Complete"), "{view}");
    assert!(view.contains("p Dashboard"), "{view}");
    assert_eq!(
        Progress::load(directory).unwrap().status(11),
        Status::InProgress
    );

    app.handle_key(KeyEvent::new(KeyCode::Up, KeyModifiers::NONE), viewport);
    let view = screen_text(&app, viewport.width, viewport.height);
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

    let view = screen_text(&app, 80, 24);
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

    let second = screen_text(&app, 80, 24);
    assert!(second.contains("2/12 complete"));
    assert!(second.contains("Day 02"));
    assert!(second.contains("All previous days complete  Yes"));
    assert!(!second.contains("Chapter ledger"));
    assert!(!second.contains("Workshop story"));

    press(&mut app, KeyCode::Down);
    let third = screen_text(&app, 80, 24);
    assert!(third.contains("Day 03"));
    assert!(third.contains("All previous days complete  No"));

    press(&mut app, KeyCode::Up);
    press(&mut app, KeyCode::Char(' '));
    press(&mut app, KeyCode::Down);
    let updated = screen_text(&app, 80, 24);
    assert!(updated.contains("3/12 complete"));
    assert!(updated.contains("Day 03"));
    assert!(updated.contains("All previous days complete  Yes"));

    press(&mut app, KeyCode::Down);
    let fourth = screen_text(&app, 80, 24);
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

    let first = screen_text(&app, 80, 24);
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

    let first = screen_text(&app, 80, 24);
    assert!(first.contains("Partridge in a pear tree"));
    assert!(first.contains("(o>"));

    press(&mut app, KeyCode::Right);
    let second = screen_text(&app, 80, 24);
    assert!(second.contains("Two turtle doves"));
    assert!(second.contains("Day 02"));

    press(&mut app, KeyCode::End);
    let last = screen_text(&app, 80, 24);
    assert!(last.contains("Twelve drummers drumming"));
    assert!(last.contains("[=]"));
    assert!(last.contains("Day 12"));
    assert!(last.contains("0/12 complete"));
}

#[test]
fn opening_counts_down_from_today_then_highlights_it_in_pipeline() {
    let temp = tempfile::tempdir().unwrap();
    let mut progress = Progress::load(temp.path().to_path_buf()).unwrap();
    progress.set_status(0, Status::Complete).unwrap();
    progress.set_status(1, Status::Complete).unwrap();
    for today in [8, 4, 12] {
        let date = NaiveDate::from_ymd_opt(2026, 12, today as u32).unwrap();
        let mut app = App::new(Progress::load(temp.path().to_path_buf()).unwrap(), date);
        app.snow = false;
        app.start_opening();

        for (day, gift) in GIFTS[..today].iter().enumerate().rev() {
            let scene = screen_text(&app, 30, 10);
            assert!(scene.contains(gift.name), "expected {}: {scene}", gift.name);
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
        let pipeline = screen_text(&app, 80, 24);
        assert!(pipeline.contains("p Dashboard"), "{pipeline}");
        let buffer = render_buffer(&app, 80, 24);
        assert_eq!(
            style_at(&buffer, &format!("> {today:02}")).bg,
            Some(SELECTION)
        );

        press(&mut app, KeyCode::Char('p'));
        let resumed = screen_text(&app, 80, 24);
        assert!(resumed.contains("2/12 complete"));
        assert!(resumed.contains(&format!("Day {today:02}")), "{resumed}");
        assert!(resumed.contains(GIFTS[today - 1].name));
        assert!(resumed.contains("All previous days complete  No"));
    }
}

#[test]
fn github_progress_opens_with_the_countdown_and_shows_the_fork() {
    let repository = "mrojas54/Christmas2026_WiR";
    let mut statuses = [Status::ToDo; crate::progress::DAY_COUNT];
    statuses[..5].fill(Status::Complete);
    statuses[5] = Status::InProgress;
    let date = NaiveDate::from_ymd_opt(2026, 12, 8).unwrap();
    let mut app = App::new(Progress::from_github(repository.to_owned(), statuses), date);

    app.start_opening();
    assert_eq!(app.opening_day(), Some(7));
    press(&mut app, KeyCode::Enter);

    let pipeline = screen_text(&app, 80, 24);
    assert!(pipeline.contains("Day 08 · Today"), "{pipeline}");
    assert!(pipeline.contains("5/12 complete"), "{pipeline}");
    assert!(
        pipeline.contains(&format!("GitHub · {repository}")),
        "{pipeline}"
    );
    let hint = "PRs · --local for checklist";
    assert!(pipeline.contains(hint), "{pipeline}");
    let compact = screen_text(&app, 30, 10);
    assert!(compact.contains("GitHub PR progress"), "{compact}");
    assert!(compact.contains(hint), "{compact}");
    assert!(compact.contains("q Quit"), "{compact}");

    press(&mut app, KeyCode::Char('d'));
    assert_eq!(app.selected_day, 4);
    press(&mut app, KeyCode::Char(' '));
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.progress.status(4), Status::Complete);
    assert!(screen_text(&app, 30, 10).contains(hint));
    assert!(app.save_feedback.is_none());
    press(&mut app, KeyCode::Char('d'));
    assert_eq!(app.selected_day, 7);
}

#[test]
fn failed_github_lookup_opens_the_saved_local_checklist() {
    let checkout = tempfile::tempdir().unwrap();
    let directory = checkout.path().join(".workshop-progress");
    let mut local = Progress::load(directory.clone()).unwrap();
    local.set_status(0, Status::Complete).unwrap();
    let lookup = Err(std::io::Error::new(
        std::io::ErrorKind::NotFound,
        "curl is unavailable",
    ));
    let mut app = App::for_launch(checkout.path(), DECEMBER_4, lookup).unwrap();

    let opening = screen_text(&app, 80, 24);
    assert!(opening.contains("Space Skip to Pipeline"), "{opening}");
    press(&mut app, KeyCode::Enter);
    let wide = screen_text(&app, 80, 24);
    assert!(wide.contains("curl is unavailable"), "{wide}");
    for (width, height) in [(80, 24), (30, 10)] {
        let pipeline = screen_text(&app, width, height);
        assert!(pipeline.contains("1/12 complete"), "{pipeline}");
        assert!(
            pipeline.contains("GitHub unavailable · Local"),
            "{pipeline}"
        );
    }

    press(&mut app, KeyCode::Char(' '));
    assert_eq!(
        Progress::load(directory).unwrap().status(3),
        Status::InProgress
    );
}

#[test]
fn day_key_toggles_between_the_calendar_day_and_last_completed_day() {
    let temp = tempfile::tempdir().unwrap();
    let mut progress = Progress::load(temp.path().to_path_buf()).unwrap();
    progress.set_status(0, Status::Complete).unwrap();
    progress.set_status(1, Status::Complete).unwrap();
    let mut app = App::new(progress, DECEMBER_4);
    press(&mut app, KeyCode::Char('p'));

    let today = screen_text(&app, 80, 24);
    assert!(today.contains("Day 04"));
    assert!(today.contains("All previous days complete  No"));

    press(&mut app, KeyCode::Char('d'));
    let completed = screen_text(&app, 80, 24);
    assert!(completed.contains("Day 02"), "{completed}");
    assert!(completed.contains("2/12 complete"));
    assert!(completed.contains("All previous days complete  Yes"));

    press(&mut app, KeyCode::Char('d'));
    let today = screen_text(&app, 80, 24);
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
    assert!(screen_text(&app, small.width, small.height).contains("Resize to 30 × 10"));

    for key in [KeyCode::End, KeyCode::Enter, KeyCode::Char(' ')] {
        assert!(!app.handle_key(KeyEvent::new(key, KeyModifiers::NONE), small));
    }
    assert_eq!(app.selected_day, 0);
    assert!(!directory.exists());
    assert!(app.handle_key(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE), small));

    let minimum = Size::new(30, 10);
    app.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE), minimum);
    let view = screen_text(&app, minimum.width, minimum.height);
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
        let view = screen_text(&app, width, height);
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
            let view = screen_text(&app, width, 24);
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

    let view = screen_text(&app, 80, 24);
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
    let back = screen_text(&app, 80, 24);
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
    let view = screen_text(&app, minimum.width, minimum.height);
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
    let view = screen_text(&app, minimum.width, minimum.height);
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
            let view = screen_text(&app, width, height);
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
    let view = screen_text(&app, 80, 24);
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
        let view = screen_text(&app, compact.width, compact.height);
        assert!(view.contains("p Pipeline"));
        assert!(view.contains("d Start/Done"), "{view}");

        app.handle_key(
            KeyEvent::new(KeyCode::Char('p'), KeyModifiers::NONE),
            compact,
        );
        app.handle_key(KeyEvent::new(KeyCode::Right, KeyModifiers::NONE), compact);
        let view = screen_text(&app, compact.width, compact.height);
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
        let view = screen_text(&app, width, 24);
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

fn render_buffer(app: &App, width: u16, height: u16) -> Buffer {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal.draw(|frame| render(frame, app)).unwrap();
    terminal.backend().buffer().clone()
}

fn style_at(buffer: &Buffer, text: &str) -> Style {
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

fn screen_text(app: &App, width: u16, height: u16) -> String {
    render_buffer(app, width, height)
        .content
        .chunks(usize::from(width))
        .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}
