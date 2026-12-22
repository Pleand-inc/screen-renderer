#![cfg(test)]

use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;

use crate::support::{SCRIPTS, text_of, tracked_files};

const CHECKS: [&str; 3] = [
    "oxlint --deny-warnings",
    "oxfmt --check",
    "tsrs -p tsconfig.json",
];

const PROGRAMS: &str = "code-checks/node_modules/.bin";

const FOLDERS_LEFT_OUT: [&str; 3] = ["code-checks", "spec-units", "target"];

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SettingsOfTheLint {
    #[serde(rename = "$schema")]
    _schema: String,
    extends: Vec<String>,
    ignore_patterns: Vec<String>,
    rules: BTreeMap<String, String>,
    overrides: Vec<FilesLeftOut>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FilesLeftOut {
    files: Vec<String>,
    rules: BTreeMap<String, String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SettingsOfTheFormat {
    #[serde(rename = "$schema")]
    _schema: String,
    print_width: u32,
    sort_imports: bool,
    ignore_patterns: Vec<String>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum OptionOfTheTypeCheck {
    Switch(bool),
    Word(String),
    Words(Vec<String>),
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SettingsOfTheTypeCheck {
    compiler_options: BTreeMap<String, OptionOfTheTypeCheck>,
    include: Vec<String>,
}

#[test]
fn git_tracks_the_scripts_as_typescript_and_no_javascript() {
    let files = tracked_files();
    for script in SCRIPTS {
        assert!(files.iter().any(|file| file == script), "{script}");
    }
    for file in &files {
        for ending in [".js", ".mjs", ".cjs", ".jsx", "package.json"] {
            assert!(!file.ends_with(ending), "{file}");
        }
    }
}

fn settings_of_the_lint() -> SettingsOfTheLint {
    serde_json::from_str(&text_of(".oxlintrc.json")).unwrap()
}

fn assert_rules(rules: &BTreeMap<String, String>, expected: &[(&str, &str)]) {
    let rules = rules
        .iter()
        .map(|(rule, level)| (rule.as_str(), level.as_str()))
        .collect::<Vec<_>>();
    assert_eq!(rules, expected);
}

#[test]
fn the_lint_takes_the_settings_of_code_checks_and_turns_on_the_two_rules_on_a_number() {
    let settings = settings_of_the_lint();
    assert_eq!(settings.extends, ["./code-checks/oxlintrc.json"]);
    assert_eq!(settings.ignore_patterns, FOLDERS_LEFT_OUT);
    assert_rules(
        &settings.rules,
        &[
            ("code-checks/no-bare-number", "error"),
            ("code-checks/no-schema-of-a-bare-number", "error"),
        ],
    );
}

#[test]
fn the_three_scripts_alone_are_left_out_of_the_rule_on_a_declared_number() {
    let overrides = settings_of_the_lint().overrides;
    assert_eq!(overrides.len(), 1);
    assert_eq!(overrides[0].files, SCRIPTS);
    assert_rules(
        &overrides[0].rules,
        &[("code-checks/no-bare-number", "off")],
    );
}

#[test]
fn no_other_file_and_no_line_changes_the_lint() {
    let files = tracked_files();
    let settings = files
        .iter()
        .filter(|file| file.contains("oxlint"))
        .collect::<Vec<_>>();
    assert_eq!(settings, [".oxlintrc.json"]);
    let is_typescript = |file: &&String| Path::new(file).extension() == Some("ts".as_ref());
    for file in files.iter().filter(is_typescript) {
        let text = text_of(file);
        assert!(!text.contains("oxlint-disable"), "{file}");
        assert!(!text.contains("eslint-disable"), "{file}");
    }
}

#[test]
fn the_format_has_the_options_of_code_checks_and_leaves_out_three_more_folders() {
    let [own, shared] = [".oxfmtrc.json", "code-checks/oxfmtrc.json"]
        .map(|path| serde_json::from_str::<SettingsOfTheFormat>(&text_of(path)).unwrap());
    assert_eq!(own.print_width, shared.print_width);
    assert_eq!(own.sort_imports, shared.sort_imports);
    let left_out = shared
        .ignore_patterns
        .into_iter()
        .chain(FOLDERS_LEFT_OUT.map(str::to_string))
        .collect::<Vec<_>>();
    assert_eq!(own.ignore_patterns, left_out);
}

#[test]
fn the_type_check_is_strict_and_turns_no_option_off() {
    let settings: SettingsOfTheTypeCheck = serde_json::from_str(&text_of("tsconfig.json")).unwrap();
    assert_eq!(settings.include, ["src/page", "tests/screens"]);
    let mut turned_on = Vec::new();
    for (name, option) in &settings.compiler_options {
        match option {
            OptionOfTheTypeCheck::Switch(is_on) => {
                assert!(is_on, "{name}");
                turned_on.push(name.as_str());
            }
            OptionOfTheTypeCheck::Word(word) => assert!(!word.is_empty(), "{name}"),
            OptionOfTheTypeCheck::Words(words) => {
                assert!(words.iter().all(|word| !word.is_empty()), "{name}");
            }
        }
    }
    for name in [
        "strict",
        "noUncheckedIndexedAccess",
        "erasableSyntaxOnly",
        "noEmit",
    ] {
        assert!(turned_on.contains(&name), "{name}");
    }
}

#[test]
fn a_step_of_the_job_runs_each_check_and_a_finding_fails_the_job() {
    let workflow = text_of(".github/workflows/check.yml");
    let steps = workflow.split("\n      - ").collect::<Vec<_>>();
    let place_of = |said: &str| {
        let places = steps
            .iter()
            .enumerate()
            .filter(|(_, step)| step.contains(said))
            .map(|(place, _)| place)
            .collect::<Vec<_>>();
        assert_eq!(places.len(), 1, "{said}");
        places[0]
    };
    let installed = place_of("Install the packages of code-checks");
    for check in CHECKS {
        let place = place_of(check);
        let step = steps[place];
        assert!(place > installed, "{check}");
        assert!(step.contains(PROGRAMS), "{step}");
        for key in ["continue-on-error", "if:", "working-directory", "||"] {
            assert!(!step.contains(key), "{key} in {step}");
        }
    }
}

#[test]
fn the_readme_lists_each_check() {
    let readme = text_of("README.md");
    let (_, section) = readme.split_once("## Working on it").unwrap();
    for said in CHECKS.into_iter().chain([PROGRAMS]) {
        assert!(section.contains(said), "{said}");
    }
}
