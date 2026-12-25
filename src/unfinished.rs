use std::fmt;
use std::fs::{self, File, TryLockError};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::process;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const ENDING: &str = ".unfinished";

const STARTING: &str = ".starting";

const LOCK: &str = "lock";

const RESULT: &str = "result";

const LONGEST_END_OF_THE_ENGINES: Duration = Duration::from_secs(20);

const BETWEEN_LOOKS_AT_THE_LOCK: Duration = Duration::from_millis(5);

#[derive(Debug)]
pub enum Failure {
    NoName(PathBuf),
    NotMade(PathBuf, io::Error),
    NotCleared(PathBuf, io::Error),
    StillHeld(PathBuf),
    NotNamed(PathBuf, io::Error),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoName(path) => write!(formatter, "`{}` names no folder", path.display()),
            Self::NotMade(path, cause) => {
                write!(
                    formatter,
                    "`{}` cannot be written to: {cause}",
                    path.display()
                )
            }
            Self::NotCleared(path, cause) => {
                write!(formatter, "`{}` cannot be cleared: {cause}", path.display())
            }
            Self::StillHeld(path) => write!(
                formatter,
                "`{}` cannot be cleared: an engine that was started for it still runs",
                path.display()
            ),
            Self::NotNamed(path, cause) => {
                write!(
                    formatter,
                    "`{}` cannot get its result: {cause}",
                    path.display()
                )
            }
        }
    }
}

pub struct Unfinished {
    target: PathBuf,
    folder: PathBuf,
    lock: File,
}

fn or_gone(done: io::Result<()>) -> io::Result<()> {
    match done {
        Err(cause) if cause.kind() != ErrorKind::NotFound => Err(cause),
        Ok(()) | Err(_) => Ok(()),
    }
}

fn clear_and_let_go_of_the_lock_at_last(folder: &Path) -> io::Result<()> {
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        if path.file_name().is_some_and(|name| name != LOCK) {
            or_gone(fs::remove_dir_all(path))?;
        }
    }
    fs::remove_file(folder.join(LOCK))?;
    or_gone(fs::remove_dir(folder))
}

fn clear_when_nothing_holds_it(folder: &Path) -> io::Result<()> {
    let lock = match File::open(folder.join(LOCK)) {
        Ok(lock) => lock,
        Err(cause) if cause.kind() == ErrorKind::NotFound => {
            return match fs::remove_dir(folder) {
                Err(cause) if cause.kind() == ErrorKind::DirectoryNotEmpty => Ok(()),
                removed => or_gone(removed),
            };
        }
        Err(cause) => return Err(cause),
    };
    match lock.try_lock() {
        Ok(()) if folder.join(LOCK).exists() => clear_and_let_go_of_the_lock_at_last(folder),
        Ok(()) | Err(TryLockError::WouldBlock) => Ok(()),
        Err(TryLockError::Error(cause)) => Err(cause),
    }
}

fn clear_what_ended_runs_left(parent: &Path, beginning: &str) -> Result<(), Failure> {
    let not_read = |cause| Failure::NotMade(parent.to_path_buf(), cause);
    for entry in fs::read_dir(parent).map_err(not_read)? {
        let path = entry.map_err(not_read)?.path();
        let name = path.file_name().and_then(|name| name.to_str());
        if name.is_some_and(|name| name.starts_with(beginning) && name.ends_with(ENDING)) {
            let cleared = clear_when_nothing_holds_it(&path);
            cleared.map_err(|cause| Failure::NotCleared(path, cause))?;
        }
    }
    Ok(())
}

fn clear_once_nothing_holds_it(folder: &Path, limit: Instant) -> Result<(), Failure> {
    loop {
        let cleared = clear_when_nothing_holds_it(folder);
        cleared.map_err(|cause| Failure::NotCleared(folder.to_path_buf(), cause))?;
        if !folder.exists() {
            return Ok(());
        }
        if Instant::now() >= limit {
            return Err(Failure::StillHeld(folder.to_path_buf()));
        }
        thread::sleep(BETWEEN_LOOKS_AT_THE_LOCK);
    }
}

fn made_beside(parent: &Path, name: &str) -> io::Result<(PathBuf, File)> {
    loop {
        let now = SystemTime::now().duration_since(UNIX_EPOCH);
        let now = now.map_err(io::Error::other)?.as_nanos();
        let own = format!("{name}.{}.{now}", process::id());
        let starting = parent.join(format!("{own}{STARTING}"));
        match fs::create_dir(&starting) {
            Err(cause) if cause.kind() == ErrorKind::AlreadyExists => {}
            Err(cause) => return Err(cause),
            Ok(()) => {
                let lock = File::create(starting.join(LOCK))?;
                lock.lock_shared()?;
                fs::create_dir(starting.join(RESULT))?;
                let folder = parent.join(format!("{own}{ENDING}"));
                fs::rename(&starting, &folder)?;
                return Ok((folder, lock));
            }
        }
    }
}

impl Unfinished {
    pub fn beside(target: &Path) -> Result<Self, Failure> {
        let name = target.file_name().and_then(|name| name.to_str());
        let name = name.ok_or_else(|| Failure::NoName(target.to_path_buf()))?;
        let parent = match target.parent() {
            Some(parent) if parent != Path::new("") => parent,
            Some(_) | None => Path::new("."),
        };
        let not_made = |cause| Failure::NotMade(target.to_path_buf(), cause);
        fs::create_dir_all(parent).map_err(not_made)?;
        clear_what_ended_runs_left(parent, &format!("{name}."))?;
        let (folder, lock) = made_beside(parent, name).map_err(not_made)?;
        Ok(Self {
            target: target.to_path_buf(),
            folder,
            lock,
        })
    }

    pub fn folder(&self) -> &Path {
        &self.folder
    }

    pub fn lock(&self) -> PathBuf {
        self.folder.join(LOCK)
    }

    pub fn result(&self) -> PathBuf {
        self.folder.join(RESULT)
    }

    pub fn finish(self) -> Result<(), Failure> {
        let named = fs::rename(self.result(), &self.target);
        let target = self.target.clone();
        self.discard()?;
        named.map_err(|cause| Failure::NotNamed(target, cause))
    }

    pub fn discard(self) -> Result<(), Failure> {
        drop(self.lock);
        let limit = Instant::now() + LONGEST_END_OF_THE_ENGINES;
        clear_once_nothing_holds_it(&self.folder, limit)
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use super::{
        Duration, Failure, File, Instant, Path, Unfinished, clear_once_nothing_holds_it, process,
        thread,
    };

    fn folder_of_the_test(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("{name}-{}", process::id()));
        if folder.exists() {
            fs::remove_dir_all(&folder).unwrap();
        }
        fs::create_dir(&folder).unwrap();
        folder
    }

    fn names_in(folder: &Path) -> Vec<String> {
        let entries = fs::read_dir(folder).unwrap();
        let mut names = entries
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect::<Vec<_>>();
        names.sort();
        names
    }

    #[test]
    fn a_result_gets_the_name_of_the_target_at_its_end() {
        let folder = folder_of_the_test("unfinished-result");
        let unfinished = Unfinished::beside(&folder.join("a/changes")).unwrap();
        fs::write(unfinished.result().join("one"), "1").unwrap();
        assert!(!folder.join("a/changes").exists());
        let names = names_in(&folder.join("a"));
        assert!(names[0].starts_with("changes.") && names[0].ends_with(".unfinished"));
        unfinished.finish().unwrap();
        assert_eq!(names_in(&folder.join("a")), ["changes"]);
        assert_eq!(names_in(&folder.join("a/changes")), ["one"]);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_target_that_got_a_result_meanwhile_keeps_it() {
        let folder = folder_of_the_test("unfinished-taken");
        let unfinished = Unfinished::beside(&folder.join("changes")).unwrap();
        fs::write(unfinished.result().join("one"), "1").unwrap();
        fs::create_dir(folder.join("changes")).unwrap();
        fs::write(folder.join("changes/other"), "2").unwrap();
        assert!(unfinished.finish().is_err());
        assert_eq!(names_in(&folder), ["changes"]);
        assert_eq!(names_in(&folder.join("changes")), ["other"]);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn what_an_ended_run_left_is_cleared_and_what_a_run_still_writes_is_not() {
        let folder = folder_of_the_test("unfinished-left");
        for name in [
            "changes.1.unfinished",
            "changes.2.unfinished",
            "other.1.unfinished",
            "changes.3",
        ] {
            fs::create_dir(folder.join(name)).unwrap();
            File::create(folder.join(name).join("lock")).unwrap();
        }
        fs::create_dir(folder.join("changes.4.unfinished")).unwrap();
        let held = File::open(folder.join("changes.2.unfinished/lock")).unwrap();
        held.lock_shared().unwrap();
        Unfinished::beside(&folder.join("changes"))
            .unwrap()
            .discard()
            .unwrap();
        assert_eq!(
            names_in(&folder),
            ["changes.2.unfinished", "changes.3", "other.1.unfinished"]
        );
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_run_clears_its_folder_only_after_the_engine_that_holds_it_ended() {
        let folder = folder_of_the_test("unfinished-held-by-an-engine");
        let unfinished = Unfinished::beside(&folder.join("changes")).unwrap();
        let hold = File::open(unfinished.lock()).unwrap();
        hold.lock_shared().unwrap();
        let profile = unfinished.result().join("profile");
        let engine = thread::spawn(move || {
            thread::sleep(Duration::from_millis(100));
            fs::create_dir_all(profile).unwrap();
            drop(hold);
        });
        unfinished.discard().unwrap();
        engine.join().unwrap();
        assert_eq!(names_in(&folder), Vec::<String>::new());
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_folder_that_an_engine_holds_past_the_limit_is_left_and_named() {
        let folder = folder_of_the_test("unfinished-held-too-long");
        let unfinished = Unfinished::beside(&folder.join("changes")).unwrap();
        let hold = File::open(unfinished.lock()).unwrap();
        hold.lock_shared().unwrap();
        let left = unfinished.folder().to_path_buf();
        drop(unfinished.lock);
        let limit = Instant::now() + Duration::from_millis(50);
        let Err(Failure::StillHeld(named)) = clear_once_nothing_holds_it(&left, limit) else {
            panic!("another end than that of a folder that is still held")
        };
        assert_eq!(named, left);
        assert!(left.join("result").exists());
        drop(hold);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn many_runs_of_one_process_at_once_each_keep_a_folder_of_their_own() {
        let folder = folder_of_the_test("unfinished-at-once");
        let runs = (0..16).map(|_| {
            let target = folder.join("changes");
            thread::spawn(move || {
                for _ in 0..40 {
                    let unfinished = Unfinished::beside(&target).unwrap();
                    fs::write(unfinished.result().join("one"), "1").unwrap();
                    unfinished.discard().unwrap();
                }
            })
        });
        for run in runs.collect::<Vec<_>>() {
            run.join().unwrap();
        }
        assert_eq!(names_in(&folder), Vec::<String>::new());
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_target_that_names_no_folder_or_stands_under_a_file_is_refused() {
        let folder = folder_of_the_test("unfinished-refused");
        fs::write(folder.join("file"), "").unwrap();
        assert!(Unfinished::beside(Path::new("/")).is_err());
        assert!(Unfinished::beside(&folder.join("file/changes")).is_err());
        fs::remove_dir_all(folder).unwrap();
    }
}
