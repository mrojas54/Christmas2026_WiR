mod chapters;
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
    widgets::ListState,
};

use chapters::CHAPTERS;
use progress::{Progress, Status};

const SNOW_INTERVAL: Duration = Duration::from_millis(120);

#[derive(Clone, Copy, PartialEq, Eq)]
enum SideView {
    Illustration,
    Story,
    Tree,
}

struct App {
    progress: Progress,
    ledger: ListState,
    side_view: SideView,
    snow: bool,
    snow_frame: usize,
    save_error: Option<String>,
}

impl App {
    fn new(progress: Progress) -> Self {
        let first_unfinished = (0..CHAPTERS.len())
            .find(|&index| progress.status(index) != Status::Complete)
            .unwrap_or(0);
        Self {
            progress,
            ledger: ListState::default().with_selected(Some(first_unfinished)),
            side_view: SideView::Illustration,
            snow: true,
            snow_frame: 0,
            save_error: None,
        }
    }

    fn selected(&self) -> usize {
        self.ledger.selected().unwrap_or(0)
    }

    fn handle_key(&mut self, key: KeyEvent) -> bool {
        if key.kind == KeyEventKind::Release {
            return false;
        }
        let selected = self.selected();
        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => return true,
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => return true,
            KeyCode::Up | KeyCode::Char('k') => {
                self.ledger.select(Some(selected.saturating_sub(1)))
            }
            KeyCode::Down | KeyCode::Char('j') => {
                self.ledger
                    .select(Some((selected + 1).min(CHAPTERS.len() - 1)));
            }
            KeyCode::Home => self.ledger.select(Some(0)),
            KeyCode::End => self.ledger.select(Some(CHAPTERS.len() - 1)),
            KeyCode::Enter | KeyCode::Char(' ') if key.kind == KeyEventKind::Press => {
                let status = self.progress.status(selected).next();
                self.save_error = self
                    .progress
                    .set_status(selected, status)
                    .err()
                    .map(|error| format!("Couldn't save Day {:02}. {error}", selected + 1));
            }
            KeyCode::Char('s') if key.kind == KeyEventKind::Press => self.snow = !self.snow,
            KeyCode::Char('t') if key.kind == KeyEventKind::Press => {
                self.side_view = if self.side_view == SideView::Story {
                    SideView::Illustration
                } else {
                    SideView::Story
                };
            }
            KeyCode::Char('p') if key.kind == KeyEventKind::Press => {
                self.side_view = if self.side_view == SideView::Tree {
                    SideView::Illustration
                } else {
                    SideView::Tree
                };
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
    let mut last_snow = Instant::now();
    loop {
        terminal.draw(|frame| ui::render(frame, app))?;
        if !app.snow || event::poll(SNOW_INTERVAL.saturating_sub(last_snow.elapsed()))? {
            if let Event::Key(key) = event::read()? {
                if app.handle_key(key) {
                    return Ok(());
                }
            }
        }
        if app.snow && last_snow.elapsed() >= SNOW_INTERVAL {
            app.snow_frame = app.snow_frame.wrapping_add(1);
            last_snow = Instant::now();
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
