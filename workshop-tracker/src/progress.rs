use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

pub const DAY_COUNT: usize = 12;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    ToDo,
    InProgress,
    Complete,
}

impl Status {
    pub fn label(self) -> &'static str {
        match self {
            Self::ToDo => "To do",
            Self::InProgress => "In progress",
            Self::Complete => "Complete",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::ToDo => Self::InProgress,
            Self::InProgress => Self::Complete,
            Self::Complete => Self::ToDo,
        }
    }

    fn record(self) -> &'static str {
        match self {
            Self::ToDo => "to-do",
            Self::InProgress => "in-progress",
            Self::Complete => "complete",
        }
    }

    fn from_record(record: &str) -> Option<Self> {
        match record.trim() {
            "to-do" => Some(Self::ToDo),
            "in-progress" => Some(Self::InProgress),
            "complete" => Some(Self::Complete),
            _ => None,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum SaveOutcome {
    Saved,
    Refreshed,
}

#[derive(Debug)]
enum Source {
    Local(PathBuf),
    GitHub(String),
}

#[derive(Debug)]
pub struct Progress {
    source: Source,
    statuses: [Status; DAY_COUNT],
}

impl Progress {
    pub fn load(directory: PathBuf) -> io::Result<Self> {
        let statuses = load_statuses(&directory)?;
        Ok(Self {
            source: Source::Local(directory),
            statuses,
        })
    }

    pub fn from_github(repository: String, statuses: [Status; DAY_COUNT]) -> Self {
        Self {
            source: Source::GitHub(repository),
            statuses,
        }
    }

    pub fn github_repository(&self) -> Option<&str> {
        match &self.source {
            Source::Local(_) => None,
            Source::GitHub(repository) => Some(repository),
        }
    }

    pub fn status(&self, day: usize) -> Status {
        self.statuses[day]
    }

    pub fn last_completed_day(&self) -> Option<usize> {
        self.statuses
            .iter()
            .rposition(|&status| status == Status::Complete)
    }

    pub fn earlier_days_complete(&self, day: usize) -> bool {
        self.statuses[..day]
            .iter()
            .all(|&status| status == Status::Complete)
    }

    pub fn count(&self, status: Status) -> usize {
        self.statuses
            .iter()
            .filter(|&&entry| entry == status)
            .count()
    }

    pub fn set_status(&mut self, day: usize, status: Status) -> io::Result<SaveOutcome> {
        let Source::Local(directory) = &self.source else {
            return Err(io::Error::other("GitHub progress comes from pull requests"));
        };
        fs::create_dir_all(directory)?;
        // Keep the lock on a separate file so replacing a day record cannot release it.
        let lock = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(directory.join(".lock"))?;
        fs4::FileExt::lock(&lock)?;

        let mut saved = load_statuses(directory)?;
        if saved[day] != self.statuses[day] {
            self.statuses = saved;
            return Ok(SaveOutcome::Refreshed);
        }

        let mut temp = tempfile::NamedTempFile::new_in(directory)?;
        writeln!(temp, "{}", status.record())?;
        temp.as_file().sync_all()?;
        temp.persist(directory.join(day_filename(day)))?;
        saved[day] = status;
        self.statuses = saved;
        Ok(SaveOutcome::Saved)
    }
}

fn load_statuses(directory: &Path) -> io::Result<[Status; DAY_COUNT]> {
    let mut statuses = [Status::ToDo; DAY_COUNT];
    for (index, status) in statuses.iter_mut().enumerate() {
        let path = directory.join(day_filename(index));
        let record = match fs::read_to_string(&path) {
            Ok(record) => record,
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            Err(error) => {
                return Err(io::Error::new(
                    error.kind(),
                    format!("Reading {}: {error}", path.display()),
                ));
            }
        };
        *status = Status::from_record(&record).ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("Unknown progress status in {}", path.display()),
            )
        })?;
    }
    Ok(statuses)
}

fn day_filename(index: usize) -> String {
    format!("day-{:02}", index + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saves_changes_to_independent_chapters_across_sessions() {
        let temp = tempfile::tempdir().unwrap();
        let directory = temp.path().join("progress");
        let mut first = Progress::load(directory.clone()).unwrap();
        let mut second = Progress::load(directory.clone()).unwrap();

        assert!(!directory.exists());
        assert_eq!(first.status(0), Status::ToDo);
        first.set_status(0, Status::InProgress).unwrap();
        second.set_status(11, Status::Complete).unwrap();

        assert_eq!(first.status(0), Status::InProgress);
        let mut reopened = Progress::load(directory.clone()).unwrap();
        assert_eq!(reopened.status(0), Status::InProgress);
        assert_eq!(reopened.status(1), Status::ToDo);
        assert_eq!(reopened.status(11), Status::Complete);

        reopened.set_status(0, Status::ToDo).unwrap();
        let reopened = Progress::load(directory).unwrap();
        assert_eq!(reopened.status(0), Status::ToDo);
        assert_eq!(reopened.status(11), Status::Complete);
    }

    #[test]
    fn stale_session_refreshes_instead_of_overwriting_a_newer_status() {
        let temp = tempfile::tempdir().unwrap();
        let directory = temp.path().to_path_buf();
        let mut first = Progress::load(directory.clone()).unwrap();
        let mut stale = Progress::load(directory.clone()).unwrap();

        first.set_status(0, Status::Complete).unwrap();
        assert_eq!(stale.status(0), Status::ToDo);
        stale.set_status(0, Status::InProgress).unwrap();

        let reopened = Progress::load(directory).unwrap();
        assert_eq!(reopened.status(0), Status::Complete);
        assert_eq!(stale.status(0), Status::Complete);
    }

    #[test]
    fn simultaneous_saves_for_one_day_only_write_one_transition() {
        let temp = tempfile::tempdir().unwrap();
        let directory = temp.path().to_path_buf();
        let mut left = Progress::load(directory.clone()).unwrap();
        let mut right = Progress::load(directory.clone()).unwrap();
        let start = std::sync::Barrier::new(2);

        let outcomes = std::thread::scope(|scope| {
            let left_save = scope.spawn(|| {
                start.wait();
                left.set_status(0, Status::InProgress).unwrap()
            });
            let right_save = scope.spawn(|| {
                start.wait();
                right.set_status(0, Status::Complete).unwrap()
            });
            (left_save.join().unwrap(), right_save.join().unwrap())
        });

        assert!(matches!(
            outcomes,
            (SaveOutcome::Saved, SaveOutcome::Refreshed)
                | (SaveOutcome::Refreshed, SaveOutcome::Saved)
        ));
        let saved = Progress::load(directory).unwrap().status(0);
        assert_eq!(left.status(0), saved);
        assert_eq!(right.status(0), saved);
    }

    #[test]
    fn failed_save_leaves_the_visible_status_unchanged() {
        let temp = tempfile::tempdir().unwrap();
        let mut progress = Progress::load(temp.path().to_path_buf()).unwrap();
        fs::create_dir(temp.path().join("day-01")).unwrap();

        assert!(progress.set_status(0, Status::Complete).is_err());
        assert_eq!(progress.status(0), Status::ToDo);
    }

    #[test]
    fn malformed_status_reports_the_affected_chapter() {
        let temp = tempfile::tempdir().unwrap();
        fs::write(temp.path().join("day-03"), "unknown\n").unwrap();

        let error = Progress::load(temp.path().to_path_buf()).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        assert!(error.to_string().contains("day-03"));
    }
}
