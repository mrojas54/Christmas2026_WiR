use std::{io, path::PathBuf};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Status {
    #[default]
    ToDo,
    InProgress,
    Complete,
}

#[derive(Debug, Default)]
pub struct Progress {
    statuses: [Status; 12],
}

impl Progress {
    pub fn load(_directory: PathBuf) -> io::Result<Self> {
        Ok(Self::default())
    }

    pub fn status(&self, chapter: usize) -> Status {
        self.statuses[chapter]
    }

    pub fn set_status(&mut self, _chapter: usize, _status: Status) -> io::Result<()> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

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
