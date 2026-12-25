#![cfg(test)]

use std::env;
use std::fs::File;
use std::os::unix::fs::symlink;
use std::path::Path;
use std::process::{self, Command};

use crate::support::{Ended, FolderOfATest, ROOT, SCRIPTS, ended, text_of};

const LINT: [&str; 2] = ["oxlint", "--deny-warnings"];

const LINT_IN_LINES: [&str; 4] = ["oxlint", "--deny-warnings", "--format", "github"];

const DECLARED_NUMBER: &str = "export const same = (value: number) => value;\n";

const SCHEMA_OF_A_NUMBER: &str =
    "declare const z: { number: () => unknown }; export const read = z.number();\n";

const FORMAT: [&str; 2] = ["oxfmt", "--check"];

const TYPES: [&str; 3] = ["tsrs", "-p", "tsconfig.json"];

const SAMPLE: &str = "a-sample-of-the-tests";

fn alone() -> File {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join("checks.lock");
    let lock = File::create(path).unwrap();
    lock.lock().unwrap();
    lock
}

fn checked(words: &[&str]) -> Ended {
    checked_in(Path::new(ROOT), words)
}

fn checked_in(folder: &Path, words: &[&str]) -> Ended {
    let programs = Path::new(ROOT).join("code-checks/node_modules/.bin");
    assert!(
        programs.is_dir(),
        "the packages of code-checks are not installed"
    );
    let path = env::var_os("PATH").unwrap();
    let paths = [programs.clone()]
        .into_iter()
        .chain(env::split_paths(&path));
    ended(
        Command::new(programs.join(words[0]))
            .args(&words[1..])
            .current_dir(folder)
            .env("PATH", env::join_paths(paths).unwrap()),
    )
}

fn sample_in(folder: &str, text: &str) -> FolderOfATest {
    let sample = FolderOfATest::at(Path::new(ROOT).join(folder).join(SAMPLE));
    sample.write("sample.ts", text);
    sample
}

fn assert_named(ended: &Ended, said: &[&str]) {
    assert!(!ended.is_well, "{}", ended.said);
    for part in said {
        assert!(ended.said.contains(part), "{part} in {}", ended.said);
    }
}

#[test]
fn the_files_of_the_branch_pass_each_check() {
    let _alone = alone();
    for words in [&LINT[..], &FORMAT[..], &TYPES[..]] {
        let ended = checked(words);
        assert!(ended.is_well, "{words:?} {}", ended.said);
    }
}

#[test]
fn a_comment_of_a_script_is_reported() {
    let _alone = alone();
    let _sample = sample_in("src/page", "// a comment\nexport const one = 1;\n");
    let file = format!("src/page/{SAMPLE}/sample.ts:1");
    assert_named(&checked(&LINT), &[&file, "code-checks(no-comments)"]);
}

#[test]
fn a_comment_of_a_file_outside_the_folders_of_the_scripts_is_reported() {
    let _alone = alone();
    for (folder, file) in [
        ("", format!("{SAMPLE}/sample.ts:1")),
        ("src", format!("src/{SAMPLE}/sample.ts:1")),
        (
            "tests/scripts",
            format!("tests/scripts/{SAMPLE}/sample.ts:1"),
        ),
    ] {
        let _sample = sample_in(folder, "// a comment\nexport const one = 1;\n");
        assert_named(&checked(&LINT), &[&file, "code-checks(no-comments)"]);
    }
}

#[test]
fn a_property_of_a_value_without_a_type_is_reported() {
    let _alone = alone();
    let _sample = sample_in(
        "tests/screens",
        "export const one = (value: any) => value.one;\n",
    );
    let file = format!("tests/screens/{SAMPLE}/sample.ts:1");
    assert_named(&checked(&LINT), &[&file, "no-unsafe-member-access"]);
}

fn lines_reported_under(rule: &str, said: &str) -> Vec<String> {
    said.lines()
        .filter(|line| line.contains(&format!("code-checks({rule})")))
        .map(str::to_string)
        .collect()
}

fn assert_a_new_file_is_reported(text: &str, rule: &str) {
    let _alone = alone();
    for folder in ["src/page", "tests/screens", "src", ""] {
        let _sample = sample_in(folder, text);
        let file = Path::new(folder).join(SAMPLE).join("sample.ts");
        let ended = checked(&LINT_IN_LINES);
        assert!(!ended.is_well, "{}", ended.said);
        let reported = lines_reported_under(rule, &ended.said);
        assert_eq!(reported.len(), 1, "{}", ended.said);
        let place = format!("file={},line=1", file.display());
        assert!(reported[0].contains(&place), "{place} in {}", ended.said);
    }
}

#[test]
fn a_declared_number_of_a_new_file_is_reported() {
    assert_a_new_file_is_reported(DECLARED_NUMBER, "no-bare-number");
}

#[test]
fn a_schema_of_a_number_of_a_new_file_is_reported() {
    assert_a_new_file_is_reported(SCHEMA_OF_A_NUMBER, "no-schema-of-a-bare-number");
}

#[test]
fn a_schema_of_a_number_and_no_declared_number_is_reported_in_the_three_scripts() {
    let _alone = alone();
    let folder = FolderOfATest::at(
        env::temp_dir().join(format!("screen-renderer-three-scripts-{}", process::id())),
    );
    symlink(
        Path::new(ROOT).join("code-checks"),
        folder.0.join("code-checks"),
    )
    .unwrap();
    for settings in [".oxlintrc.json", "tsconfig.json"] {
        folder.write(settings, &text_of(settings));
    }
    for script in SCRIPTS {
        folder.write(script, &[SCHEMA_OF_A_NUMBER, DECLARED_NUMBER].concat());
    }
    let ended = checked_in(&folder.0, &LINT_IN_LINES);
    let reported = lines_reported_under("no-schema-of-a-bare-number", &ended.said);
    assert_eq!(reported.len(), SCRIPTS.len(), "{}", ended.said);
    for script in SCRIPTS {
        let place = format!("file={script},line=1");
        assert!(ended.said.contains(&place), "{place} in {}", ended.said);
    }
    let left_out = lines_reported_under("no-bare-number", &ended.said);
    assert_eq!(left_out, Vec::<String>::new());
}

#[test]
fn a_file_of_an_ignored_folder_is_not_reported() {
    let _alone = alone();
    let _sample = sample_in("target", "// a comment\nexport const one = 1;\n");
    let ended = checked(&LINT);
    assert!(ended.is_well, "{}", ended.said);
}

#[test]
fn a_warning_fails_the_lint() {
    let _alone = alone();
    let sample = sample_in("src/page", "// a comment\nexport const one = 1;\n");
    sample.write(
        "warning.json",
        r#"{ "extends": ["../../../.oxlintrc.json"], "rules": { "code-checks/no-comments": "warn" } }"#,
    );
    let folder = format!("src/page/{SAMPLE}");
    let settings = format!("{folder}/warning.json");
    let words = ["--format", "github", "--config", &settings, &folder];
    let ended = checked(&[&LINT[..], &words[..]].concat());
    assert_named(&ended, &["::warning file=", "code-checks(no-comments)"]);
    assert!(!ended.said.contains("::error"), "{}", ended.said);
}

#[test]
fn a_script_with_another_format_is_named() {
    let _alone = alone();
    let _sample = sample_in("src/page", "export const one  = 1;\n");
    let file = format!("src/page/{SAMPLE}/sample.ts");
    assert_named(&checked(&FORMAT), &[&file]);
}

#[test]
fn a_value_that_does_not_fit_its_type_is_named() {
    let _alone = alone();
    let _sample = sample_in("src/page", "export const one: number = \"one\";\n");
    let file = format!("src/page/{SAMPLE}/sample.ts");
    assert_named(&checked(&TYPES), &[&file, "TS2322"]);
}

#[test]
fn a_script_that_imports_a_kind_is_named() {
    let _alone = alone();
    let _sample = sample_in(
        "src/page",
        "import { place } from \"code-checks/values/places\";\n\nexport const first = place.of(0);\n",
    );
    let file = format!("src/page/{SAMPLE}/sample.ts");
    assert_named(
        &checked(&TYPES),
        &[&file, "TS2307", "code-checks/values/places"],
    );
}

#[test]
fn syntax_that_leaves_code_behind_is_named() {
    let _alone = alone();
    let _sample = sample_in("src/page", "export enum One {\n  Two,\n}\n");
    let file = format!("src/page/{SAMPLE}/sample.ts");
    assert_named(&checked(&TYPES), &[&file, "TS1294"]);
}
