#![cfg(test)]

use std::env;
use std::fs::File;
use std::path::Path;
use std::process::Command;

use crate::support::{Ended, FolderOfATest, ROOT, ended};

const LINT: [&str; 2] = ["oxlint", "--deny-warnings"];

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
            .current_dir(ROOT)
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
    let _sample = sample_in("", "// a comment\nexport const one = 1;\n");
    let file = format!("{SAMPLE}/sample.ts:1");
    assert_named(&checked(&LINT), &[&file, "code-checks(no-comments)"]);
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
fn syntax_that_leaves_code_behind_is_named() {
    let _alone = alone();
    let _sample = sample_in("src/page", "export enum One {\n  Two,\n}\n");
    let file = format!("src/page/{SAMPLE}/sample.ts");
    assert_named(&checked(&TYPES), &[&file, "TS1294"]);
}
