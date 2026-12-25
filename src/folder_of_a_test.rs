#![cfg(test)]

use std::env;
use std::fs;
use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::process;
use std::thread;
use std::time::{Duration, Instant};

const LONGEST_REMOVAL: Duration = Duration::from_secs(20);

pub struct FolderOfATest(PathBuf);

pub fn folder_of(name: &str) -> FolderOfATest {
    let name = format!("screen-renderer-{name}-{}", process::id());
    FolderOfATest::at(env::temp_dir().join(name))
}

impl FolderOfATest {
    pub fn at(path: PathBuf) -> Self {
        if path.exists() {
            fs::remove_dir_all(&path).unwrap();
        }
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn is_gone(&self) -> bool {
        fs::remove_dir_all(&self.0).is_ok() || !self.0.exists()
    }
}

impl Deref for FolderOfATest {
    type Target = Path;

    fn deref(&self) -> &Path {
        &self.0
    }
}

impl Drop for FolderOfATest {
    fn drop(&mut self) {
        let limit = Instant::now() + LONGEST_REMOVAL;
        while !self.is_gone() {
            if Instant::now() > limit {
                assert!(thread::panicking(), "{} is left", self.0.display());
                return;
            }
            thread::sleep(Duration::from_millis(20));
        }
    }
}
