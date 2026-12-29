#![cfg(test)]

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::Command;

use serde::Deserialize;

use crate::folder_of_a_test::folder_of;
use crate::support::{CHECK, ROOT, SYSTEMS, ended, git, job_of, text_of, tracked_files};

const TOOL: &str = "spec-units";

const START_OF_THE_TOOL: &str = "node code-checks/scripts/run-a-released-tool.ts spec-units";

const CHECK_OF_THE_SPECS: &str = "node code-checks/scripts/run-a-released-tool.ts spec-units check";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ReleasedTool {
    repository: String,
    version: String,
    sha256: BTreeMap<String, String>,
}

#[test]
fn the_entry_of_the_tool_names_its_release_and_a_checksum_for_each_system() {
    let tools: BTreeMap<String, ReleasedTool> =
        serde_json::from_str(&text_of("released-tools.json")).unwrap();
    let tool = &tools[TOOL];
    assert_eq!(tool.repository, "Pleand-inc/spec-units");
    let numbers = tool.version.split('.').collect::<Vec<_>>();
    assert_eq!(numbers.len(), 3, "{}", tool.version);
    for number in numbers {
        assert!(number.parse::<u32>().is_ok(), "{}", tool.version);
    }
    let mut systems = SYSTEMS;
    systems.sort_unstable();
    assert_eq!(tool.sha256.keys().collect::<Vec<_>>(), systems);
    for checksum in tool.sha256.values() {
        assert_eq!(checksum.len(), 64, "{checksum}");
        assert!(checksum.chars().all(|sign| sign.is_ascii_hexdigit()));
    }
}

#[test]
fn git_tracks_nothing_of_the_tool() {
    assert!(!text_of(".gitmodules").contains(TOOL));
    for file in tracked_files() {
        assert!(!Path::new(&file).starts_with(TOOL), "{file}");
    }
}

fn status_with(name: &str, file: &str) -> String {
    let folder = folder_of(name);
    git(&folder, &["init", "--quiet"]);
    folder.write(".gitignore", &text_of(".gitignore"));
    folder.write("specs/spec.md", "a spec");
    git(&folder, &["add", "."]);
    folder.write(file, "a text");
    let status = ended(
        Command::new("git")
            .current_dir(&*folder)
            .args(["status", "--short"]),
    );
    assert!(status.is_well, "{}", status.said);
    status.said
}

#[test]
fn a_folder_of_the_tool_that_a_checkout_kept_is_ignored() {
    let status = status_with("kept-tool", "spec-units/Cargo.toml");
    assert!(!status.contains(TOOL), "{status}");
}

#[test]
fn a_folder_with_the_name_of_the_tool_below_the_root_is_not_ignored() {
    let status = status_with("tool-below", "specs/spec-units/spec.md");
    assert!(status.contains("?? specs/spec-units/\n"), "{status}");
}

fn place_of_the_step(steps: &[&str], said: &str) -> usize {
    let places = steps
        .iter()
        .enumerate()
        .filter(|(_, step)| step.contains(said))
        .map(|(place, _)| place)
        .collect::<Vec<_>>();
    assert_eq!(places.len(), 1, "{said}");
    places[0]
}

#[test]
fn one_step_of_the_workflows_names_the_tool_and_checks_the_specs_after_the_install() {
    let workflows = fs::read_dir(Path::new(ROOT).join(".github/workflows")).unwrap();
    let mentions = workflows
        .map(|workflow| fs::read_to_string(workflow.unwrap().path()).unwrap())
        .map(|text| text.matches(TOOL).count())
        .sum::<usize>();
    assert_eq!(mentions, 1);
    let job = job_of(CHECK, "check");
    let steps = job.split("\n      - ").collect::<Vec<_>>();
    let place = place_of_the_step(&steps, TOOL);
    assert!(place > place_of_the_step(&steps, "Install the packages of code-checks"));
    let (_, run) = steps[place].split_once("\n        run: ").unwrap();
    assert_eq!(run, CHECK_OF_THE_SPECS);
}

fn keys_at(indent: &str, text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|line| line.strip_prefix(indent))
        .filter(|line| !line.starts_with(' '))
        .filter_map(|line| line.split_once(':'))
        .map(|(key, _)| key.to_string())
        .collect()
}

fn assert_none_of(refused: &[&str], keys: &[String]) {
    for key in refused {
        assert!(!keys.iter().any(|held| held == key), "{key} in {keys:?}");
    }
}

#[test]
fn nothing_keeps_the_check_of_the_specs_from_the_root_or_its_failure_from_the_run() {
    let job = job_of(CHECK, "check");
    let steps = job.split("\n      - ").collect::<Vec<_>>();
    let step = format!("        {}", steps[place_of_the_step(&steps, TOOL)]);
    let keys_of_the_step = keys_at("        ", &step);
    assert_eq!(keys_of_the_step[0], "name");
    assert_none_of(
        &["if", "continue-on-error", "working-directory", "shell"],
        &keys_of_the_step,
    );
    let keys_of_the_job = keys_at("    ", &job);
    assert_eq!(keys_of_the_job[0], "runs-on");
    assert_none_of(&["if", "continue-on-error", "defaults"], &keys_of_the_job);
    let keys_of_the_workflow = keys_at("", &text_of(CHECK));
    assert_eq!(keys_of_the_workflow[0], "name");
    assert_none_of(&["defaults"], &keys_of_the_workflow);
}

#[test]
fn the_readme_starts_the_tool_by_its_script_alone_and_says_where_its_version_stands() {
    let readme = text_of("README.md");
    let (_, rest) = readme.split_once("\n## Working on it\n").unwrap();
    let (section, _) = rest.split_once("\n## ").unwrap();
    assert!(section.contains(&format!("\n| `{CHECK_OF_THE_SPECS}` |")));
    assert!(section.contains(&format!("`{START_OF_THE_TOOL} start <name>`")));
    assert!(section.contains("in the version that stands in `released-tools.json`"));
    let commands = section
        .split('`')
        .skip(1)
        .step_by(2)
        .flat_map(str::lines)
        .filter(|command| command.contains(TOOL) && *command != TOOL);
    for command in commands {
        assert!(command.starts_with(START_OF_THE_TOOL), "{command}");
    }
}
