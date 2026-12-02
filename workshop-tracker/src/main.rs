mod gifts;
mod progress;
mod ui;

use std::{
    env, io,
    path::PathBuf,
    time::{Duration, Instant},
};

use ratatui::{
    DefaultTerminal,
    crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers},
};

use progress::{DAY_COUNT, Progress, Status};

const FRAME_INTERVAL: Duration = Duration::from_millis(120);
const FRAMES_PER_GIFT: usize = 5;

struct App {
    progress: Progress,
    selected_day: usize,
    snow: bool,
    snow_frame: usize,
    opening_frame: Option<usize>,
    save_error: Option<String>,
}

impl App {
    fn new(progress: Progress) -> Self {
        let selected_day = (0..DAY_COUNT)
            .find(|&index| progress.status(index) != Status::Complete)
            .unwrap_or(DAY_COUNT - 1);
        Self {
            progress,
            selected_day,
            snow: true,
            snow_frame: 0,
            opening_frame: None,
            save_error: None,
        }
    }

    fn opening_day(&self) -> Option<usize> {
        self.opening_frame.map(|frame| frame / FRAMES_PER_GIFT)
    }

    fn advance_animation(&mut self) {
        if self.snow {
            self.snow_frame = self.snow_frame.wrapping_add(1);
        }
        self.opening_frame = self
            .opening_frame
            .map(|frame| frame + 1)
            .filter(|&frame| frame < FRAMES_PER_GIFT * DAY_COUNT);
    }

    fn handle_key(&mut self, key: KeyEvent) -> bool {
        if key.kind == KeyEventKind::Release {
            return false;
        }
        let day = self.selected_day;
        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => return true,
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => return true,
            KeyCode::Char('s') if key.kind == KeyEventKind::Press => self.snow = !self.snow,
            _ if self.opening_frame.is_some() => {
                if key.kind == KeyEventKind::Press
                    && matches!(key.code, KeyCode::Enter | KeyCode::Char(' '))
                {
                    self.opening_frame = None;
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
            KeyCode::Enter | KeyCode::Char(' ') if key.kind == KeyEventKind::Press => {
                let status = self.progress.status(day).next();
                self.save_error = self
                    .progress
                    .set_status(day, status)
                    .err()
                    .map(|error| format!("Couldn't save Day {:02}. {error}", day + 1));
            }
            _ => {}
        }
        false
    }
}

fn main() -> io::Result<()> {
    let mut app = App::new(Progress::load(progress_directory()?)?);
    let mut terminal = ratatui::try_init()?;
    let result = run(&mut terminal, &mut app);
    let restored = ratatui::try_restore();
    result.and(restored)
}

fn run(terminal: &mut DefaultTerminal, app: &mut App) -> io::Result<()> {
    app.opening_frame = Some(0);
    let mut last_tick = Instant::now();
    loop {
        let area = terminal.draw(|frame| ui::render(frame, app))?.area;
        let animated = ui::fits(area) && (app.snow || app.opening_frame.is_some());
        if !animated || event::poll(FRAME_INTERVAL.saturating_sub(last_tick.elapsed()))? {
            if let Event::Key(key) = event::read()? {
                if app.handle_key(key) {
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

fn progress_directory() -> io::Result<PathBuf> {
    let cwd = env::current_dir()?;
    let root = cwd
        .ancestors()
        .find(|directory| directory.join("workshop-tracker/Cargo.toml").is_file())
        .unwrap_or(&cwd);
    Ok(root.join(".workshop-progress"))
}
