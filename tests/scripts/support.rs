#![cfg(test)]

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const ROOT: &str = env!("CARGO_MANIFEST_DIR");

pub const SCRIPTS: [&str; 3] = [
    "src/page/reader.ts",
    "src/page/same_for_both_builds.ts",
    "tests/screens/what-appears.ts",
];

pub struct Ended {
    pub is_well: bool,
    pub said: String,
}

pub fn ended(command: &mut Command) -> Ended {
    let output = command.output().unwrap();
    Ended {
        is_well: output.status.success(),
        said: [output.stdout, output.stderr]
            .map(|said| String::from_utf8(said).unwrap())
            .concat(),
    }
}

pub fn text_of(path: &str) -> String {
    fs::read_to_string(Path::new(ROOT).join(path)).unwrap()
}

pub fn tracked_files() -> Vec<String> {
    let listed = ended(Command::new("git").current_dir(ROOT).args([
        "ls-files",
        "--",
        ":!code-checks",
        ":!spec-units",
    ]));
    assert!(listed.is_well, "{}", listed.said);
    listed.said.lines().map(str::to_string).collect()
}

pub struct FolderOfATest(pub PathBuf);

impl FolderOfATest {
    pub fn at(path: PathBuf) -> Self {
        if path.exists() {
            fs::remove_dir_all(&path).unwrap();
        }
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    pub fn write(&self, path: &str, text: &str) {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
}

impl Drop for FolderOfATest {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
