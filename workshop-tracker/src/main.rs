mod gifts;
mod github;
mod progress;
mod ui;

use std::{
    env, io,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use chrono::{Datelike, Local, NaiveDate};
use ratatui::{
    DefaultTerminal,
    crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers},
    layout::Size,
};

use progress::{DAY_COUNT, Progress, SaveOutcome, Status};

const FRAME_INTERVAL: Duration = Duration::from_millis(120);
const FRAMES_PER_GIFT: usize = 5;

enum SaveFeedback {
    Saved { day: usize, status: Status },
    Refreshed { day: usize },
    Error { day: usize, message: String },
}

struct App {
    progress: Progress,
    starting_day: usize,
    calendar_start: bool,
    selected_day: usize,
    snow: bool,
    pipeline: bool,
    snow_frame: usize,
    opening_frame: Option<usize>,
    github_error: Option<io::Error>,
    save_feedback: Option<SaveFeedback>,
}

impl App {
    fn new(progress: Progress, today: NaiveDate) -> Self {
        let day_of_month = today.day() as usize;
        let calendar_start = today.month() == 12 && day_of_month <= DAY_COUNT;
        let starting_day = if calendar_start {
            day_of_month - 1
        } else {
            (0..DAY_COUNT)
                .find(|&index| progress.status(index) != Status::Complete)
                .unwrap_or(DAY_COUNT - 1)
        };
        Self {
            progress,
            starting_day,
            calendar_start,
            selected_day: starting_day,
            snow: true,
            pipeline: true,
            snow_frame: 0,
            opening_frame: None,
            github_error: None,
            save_feedback: None,
        }
    }

    fn for_launch(
        root: &Path,
        today: NaiveDate,
        github_progress: io::Result<Option<Progress>>,
    ) -> io::Result<Self> {
        let (progress, github_error) = match github_progress {
            Ok(Some(progress)) => (progress, None),
            local => (
                Progress::load(root.join(".workshop-progress"))?,
                local.err(),
            ),
        };
        let mut app = Self::new(progress, today);
        app.github_error = github_error;
        app.start_opening();
        Ok(app)
    }

    fn opening_day(&self) -> Option<usize> {
        self.opening_frame
            .and_then(|frame| self.starting_day.checked_sub(frame / FRAMES_PER_GIFT))
    }

    fn start_opening(&mut self) {
        self.opening_frame = Some(0);
    }

    fn advance_animation(&mut self) {
        if self.snow {
            self.snow_frame = self.snow_frame.wrapping_add(1);
        }
        self.opening_frame = self
            .opening_frame
            .map(|frame| frame + 1)
            .filter(|&frame| frame < FRAMES_PER_GIFT * (self.starting_day + 1));
    }

    fn handle_key(&mut self, key: KeyEvent, viewport: Size) -> bool {
        if key.kind == KeyEventKind::Release {
            return false;
        }
        let day = self.selected_day;
        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => return true,
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => return true,
            _ if !ui::fits(viewport) => {}
            KeyCode::Char('s') if key.kind == KeyEventKind::Press => self.snow = !self.snow,
            _ if self.opening_frame.is_some() => {
                if key.kind == KeyEventKind::Press
                    && matches!(key.code, KeyCode::Enter | KeyCode::Char(' '))
                {
                    self.opening_frame = None;
                }
            }
            KeyCode::Char('p') if key.kind == KeyEventKind::Press => {
                self.pipeline = !self.pipeline;
            }
            KeyCode::Char('d') if key.kind == KeyEventKind::Press => {
                if let Some(last_completed) = self.progress.last_completed_day() {
                    self.selected_day = if day == last_completed {
                        self.starting_day
                    } else {
                        last_completed
                    };
                }
            }
            KeyCode::Left | KeyCode::Up | KeyCode::Char('k') => {
                self.selected_day = day.saturating_sub(1);
            }
            KeyCode::Right | KeyCode::Down | KeyCode::Char('j') => {
                self.selected_day = (day + 1).min(DAY_COUNT - 1);
            }
            KeyCode::Home => self.selected_day = 0,
            KeyCode::End => self.selected_day = DAY_COUNT - 1,
            KeyCode::Enter | KeyCode::Char(' ')
                if key.kind == KeyEventKind::Press
                    && self.progress.github_repository().is_none() =>
            {
                let status = self.progress.status(day).next();
                self.save_feedback = Some(match self.progress.set_status(day, status) {
                    Ok(SaveOutcome::Saved) => SaveFeedback::Saved {
                        day: day + 1,
                        status,
                    },
                    Ok(SaveOutcome::Refreshed) => SaveFeedback::Refreshed { day: day + 1 },
                    Err(error) => SaveFeedback::Error {
                        day: day + 1,
                        message: error.to_string(),
                    },
                });
            }
            _ => {}
        }
        if self.selected_day != day {
            self.save_feedback = None;
        }
        false
    }
}

fn main() -> io::Result<()> {
    let mut local = false;
    for argument in env::args_os().skip(1) {
        match argument.to_str() {
            Some("--local") => local = true,
            Some("--preview-opening") => {} // Accept existing demo commands.
            Some("--help" | "-h") => {
                println!("Usage: workshop-tracker [--local]");
                return Ok(());
            }
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!("Unknown argument: {}", argument.to_string_lossy()),
                ));
            }
        }
    }
    let root = workshop_root()?;
    let github_progress = if local { Ok(None) } else { github::load(&root) };
    let mut app = App::for_launch(&root, Local::now().date_naive(), github_progress)?;
    let mut terminal = ratatui::try_init()?;
    let result = run(&mut terminal, &mut app);
    let restored = ratatui::try_restore();
    result.and(restored)
}

fn run(terminal: &mut DefaultTerminal, app: &mut App) -> io::Result<()> {
    let mut last_tick = Instant::now();
    loop {
        let area = terminal.draw(|frame| ui::render(frame, app))?.area;
        let animated = ui::fits(area.as_size()) && (app.snow || app.opening_frame.is_some());
        if !animated || event::poll(FRAME_INTERVAL.saturating_sub(last_tick.elapsed()))? {
            if let Event::Key(key) = event::read()? {
                if app.handle_key(key, terminal.size()?) {
                    return Ok(());
                }
            }
        }
        if last_tick.elapsed() >= FRAME_INTERVAL {
            if animated {
                app.advance_animation();
            }
            last_tick = Instant::now();
        }
    }
}

fn workshop_root() -> io::Result<PathBuf> {
    let cwd = env::current_dir()?;
    let root = cwd
        .ancestors()
        .find(|directory| directory.join("workshop-tracker/Cargo.toml").is_file())
        .unwrap_or(&cwd);
    Ok(root.to_path_buf())
}
