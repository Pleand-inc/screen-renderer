#![cfg(test)]

use std::fs;
use std::path::Path;
use std::process::Command;

use crate::folder_of_a_test::{FolderOfATest, folder_of};
use crate::support::{Ended, ended, text_of};

const RELEASE: &str = ".github/workflows/release.yml";

const CHECK: &str = ".github/workflows/check.yml";

const STEP: &str = "Fail when the version is not new";

const ONLY_FOR_MAIN: &str = "        if: github.base_ref == 'main'\n";

const JOBS_THAT_BUILD: [&str; 3] = ["darwin", "linux-arm64", "linux-amd64"];

const SYSTEMS: [&str; 4] = ["darwin-arm64", "darwin-amd64", "linux-arm64", "linux-amd64"];

const RELEASES: &str = "https://github.com/Pleand-inc/screen-renderer/releases/latest/download";

fn is_a_name(line: &str) -> bool {
    line.ends_with(':')
        && line
            .strip_prefix("  ")
            .is_some_and(|name| !name.starts_with(' '))
}

fn job_of(workflow: &str, name: &str) -> String {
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

fn step_in(job: &str) -> String {
    let steps = job
        .split("\n      - ")
        .filter(|step| step.starts_with(&format!("name: {STEP}\n")))
        .collect::<Vec<_>>();
    assert_eq!(steps.len(), 1);
    format!("{}\n", steps[0])
}

fn commands_of(step: &str) -> String {
    let (_, commands) = step.split_once("        run: |\n").unwrap();
    commands
        .lines()
        .map(|line| format!("{}\n", line.trim_start_matches("          ")))
        .collect()
}

fn git(folder: &Path, words: &[&str]) {
    let run = ended(Command::new("git").current_dir(folder).args(words));
    assert!(run.is_well, "{}", run.said);
}

fn repository_with(name: &str, tags: &[&str]) -> FolderOfATest {
    let folder = folder_of(name);
    git(&folder, &["init", "--quiet", "released"]);
    git(&folder, &["init", "--quiet", "work"]);
    let released = folder.join("released");
    git(
        &released,
        &[
            "-c",
            "user.name=test",
            "-c",
            "user.email=test@localhost",
            "commit",
            "--quiet",
            "--no-verify",
            "--allow-empty",
            "--message=first",
        ],
    );
    for tag in tags {
        git(
            &released,
            &["update-ref", &format!("refs/tags/{tag}"), "HEAD"],
        );
    }
    git(
        &folder.join("work"),
        &["remote", "add", "origin", "../released"],
    );
    folder
}

fn looked_at(folder: &FolderOfATest, version: &str) -> Ended {
    let manifest = format!("[package]\nname = \"a\"\nversion = \"{version}\"\n");
    folder.write("work/Cargo.toml", &manifest);
    let commands = commands_of(&step_in(&job_of(RELEASE, "look")));
    ended(
        Command::new("bash")
            .args(["--noprofile", "--norc", "-eo", "pipefail", "-c", &commands])
            .current_dir(folder.join("work")),
    )
}

#[test]
fn a_version_higher_than_each_released_one_is_new() {
    for (name, tags) in [
        ("no-tag", [].as_slice()),
        ("two-tags", ["v0.2.0", "v0.9.1"].as_slice()),
    ] {
        let run = looked_at(&repository_with(name, tags), "0.10.0");
        assert!(run.is_well, "{name}: {}", run.said);
    }
}

#[test]
fn a_version_that_is_released_or_lower_or_no_three_numbers_is_refused_with_its_name() {
    let folder = repository_with("not-new", &["v0.2.0", "v0.9.1"]);
    for version in ["0.9.1", "0.2.0", "0.3.0", "1.0.0-rc.1"] {
        let run = looked_at(&folder, version);
        assert!(!run.is_well, "{version}");
        assert!(run.said.contains(version), "{}", run.said);
    }
}

#[test]
fn tags_that_cannot_be_read_end_the_step() {
    let folder = repository_with("no-remote", &[]);
    fs::remove_dir_all(folder.join("released")).unwrap();
    assert!(!looked_at(&folder, "0.10.0").is_well);
}

#[test]
fn the_check_of_a_pull_request_into_main_runs_the_step_of_the_release() {
    let step = step_in(&job_of(CHECK, "check"));
    assert_eq!(step.matches("if: ").count(), 1, "{step}");
    assert!(step.contains(ONLY_FOR_MAIN), "{step}");
    assert!(!step.contains("continue-on-error"), "{step}");
    assert_eq!(
        commands_of(&step),
        commands_of(&step_in(&job_of(RELEASE, "look")))
    );
}

#[test]
fn a_push_to_main_alone_starts_the_release_and_no_run_is_cancelled() {
    let text = text_of(RELEASE);
    let (head, _) = text.split_once("\npermissions:").unwrap();
    assert_eq!(
        head,
        "name: release\n\non:\n  push:\n    branches:\n      - main\n\nconcurrency:\n  group: release\n  cancel-in-progress: false\n"
    );
}

#[test]
fn each_build_waits_for_the_look_and_the_release_for_each_build() {
    for name in JOBS_THAT_BUILD {
        assert!(job_of(RELEASE, name).starts_with("    needs: look\n"));
    }
    let publish = job_of(RELEASE, "publish");
    assert!(publish.starts_with("    needs: [look, darwin, linux-arm64, linux-amd64]\n"));
    for job in JOBS_THAT_BUILD.map(|name| job_of(RELEASE, name)) {
        assert!(!job.contains("if: ") && !job.contains("continue-on-error"));
    }
    assert!(!publish.contains("if: ") && !publish.contains("continue-on-error"));
}

#[test]
fn one_step_writes_to_the_repository_and_gives_the_release_its_five_files() {
    let text = text_of(RELEASE);
    assert_eq!(text.matches(": write").count(), 1);
    assert_eq!(text.matches("github.token").count(), 1);
    assert!(text.contains("\npermissions:\n  contents: read\n"));
    let publish = job_of(RELEASE, "publish");
    assert!(publish.contains("      contents: write"));
    let (_, command) = publish.split_once("gh release create").unwrap();
    let files = command
        .split_whitespace()
        .filter(|word| word.ends_with(".tar.gz") || *word == "SHA256SUMS")
        .collect::<Vec<_>>();
    let mut wanted = SYSTEMS
        .map(|system| format!("screen-renderer-{system}.tar.gz"))
        .to_vec();
    wanted.push("SHA256SUMS".to_string());
    assert_eq!(files, wanted);
}

fn commands_of_the_readme() -> String {
    let readme = text_of("README.md");
    let blocks = readme
        .split("```sh\n")
        .skip(1)
        .filter_map(|rest| rest.split_once("```").map(|(block, _)| block))
        .filter(|block| block.contains("SHA256SUMS"))
        .collect::<Vec<_>>();
    assert_eq!(blocks.len(), 1);
    blocks[0].to_string()
}

fn shell(folder: &Path, commands: &str) -> Ended {
    ended(
        Command::new("sh")
            .args(["-c", commands])
            .current_dir(folder),
    )
}

fn release_in(folder: &FolderOfATest) {
    for system in SYSTEMS {
        folder.write(&format!("built/{system}/screen-renderer"), system);
        let packed = shell(
            folder,
            &format!(
                "mkdir -p release && tar -czf release/screen-renderer-{system}.tar.gz -C built/{system} screen-renderer"
            ),
        );
        assert!(packed.is_well, "{}", packed.said);
    }
    let summed = shell(
        &folder.join("release"),
        "shasum --algorithm 256 screen-renderer-*.tar.gz > SHA256SUMS",
    );
    assert!(summed.is_well, "{}", summed.said);
}

fn installed(folder: &FolderOfATest, system: &str) -> Ended {
    let place = folder.join(format!("place-{system}"));
    fs::create_dir_all(&place).unwrap();
    let commands = commands_of_the_readme();
    assert!(commands.contains("system=darwin-arm64\n") && commands.contains(RELEASES));
    let from = format!("file://{}", folder.join("release").display());
    shell(
        &place,
        &commands
            .replace("system=darwin-arm64\n", &format!("system={system}\n"))
            .replace(RELEASES, &from),
    )
}

#[test]
fn the_commands_of_the_readme_unpack_the_program_of_each_system() {
    let folder = folder_of("release");
    release_in(&folder);
    for system in SYSTEMS {
        let run = installed(&folder, system);
        assert!(run.is_well, "{}", run.said);
        let program = folder.join(format!("place-{system}/screen-renderer"));
        assert_eq!(fs::read_to_string(program).unwrap(), system);
    }
}

#[test]
fn the_commands_of_the_readme_unpack_no_archive_that_differs_from_its_checksum() {
    let folder = folder_of("changed-release");
    release_in(&folder);
    let archive = folder.join("release/screen-renderer-linux-amd64.tar.gz");
    let other = folder.join("release/screen-renderer-linux-arm64.tar.gz");
    fs::copy(other, archive).unwrap();
    assert!(!installed(&folder, "linux-amd64").is_well);
    assert!(!folder.join("place-linux-amd64/screen-renderer").exists());
}

#[test]
fn the_readme_gives_the_release_before_the_build_and_says_what_it_needs() {
    let readme = text_of("README.md");
    let (_, rest) = readme.split_once("\n## Use\n").unwrap();
    let (section, _) = rest.split_once("\n## ").unwrap();
    let release = section.find(RELEASES).unwrap();
    let build = section.find("cargo install").unwrap();
    assert!(release < build);
    let said = SYSTEMS.map(|system| format!("`{system}`"));
    for word in said
        .iter()
        .map(String::as_str)
        .chain(["needs no Rust", "Ubuntu 24.04"])
    {
        assert!(section.contains(word), "{word}");
    }
}
