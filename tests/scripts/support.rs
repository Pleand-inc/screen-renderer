#![cfg(test)]

use std::env;
use std::fs;
use std::path::Path;
use std::process::Command;

use crate::folder_of_a_test::FolderOfATest;

pub const ROOT: &str = env!("CARGO_MANIFEST_DIR");

pub const SCRIPTS: [&str; 3] = [
    "src/page/reader.ts",
    "src/page/same_for_both_builds.ts",
    "tests/screens/what-appears.ts",
];

pub const CHECK: &str = ".github/workflows/check.yml";

pub const SYSTEMS: [&str; 4] = ["darwin-arm64", "darwin-amd64", "linux-arm64", "linux-amd64"];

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
    let listed =
        ended(
            Command::new("git")
                .current_dir(ROOT)
                .args(["ls-files", "--", ":!code-checks"]),
        );
    assert!(listed.is_well, "{}", listed.said);
    listed.said.lines().map(str::to_string).collect()
}

fn is_a_name(line: &str) -> bool {
    line.ends_with(':')
        && line
            .strip_prefix("  ")
            .is_some_and(|name| !name.starts_with(' '))
}

pub fn job_of(workflow: &str, name: &str) -> String {
    let text = text_of(workflow);
    let (_, jobs) = text.split_once("\njobs:\n").unwrap();
    let job = jobs
        .lines()
        .skip_while(|line| *line != format!("  {name}:"))
        .skip(1)
        .take_while(|line| !is_a_name(line))
        .collect::<Vec<_>>();
    assert!(!job.is_empty(), "{workflow} holds no job {name}");
    job.join("\n")
}

pub fn git(folder: &Path, words: &[&str]) {
    let run = ended(Command::new("git").current_dir(folder).args(words));
    assert!(run.is_well, "{}", run.said);
}

impl FolderOfATest {
    pub fn write(&self, path: &str, text: &str) {
        let path = self.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
}
