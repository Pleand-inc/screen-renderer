#![cfg(test)]

use std::env;
use std::fs;
use std::path::Path;
use std::process::{self, Command};

use crate::support::{Ended, FolderOfATest, ROOT, SCRIPTS, ended, text_of};

struct Built {
    ended: Ended,
    folder: FolderOfATest,
}

impl Built {
    fn script(&self, name: &str) -> String {
        fs::read_to_string(self.folder.0.join("out").join(name)).unwrap()
    }
}

fn built_with(name: &str, reader: &str) -> Built {
    let folder = FolderOfATest::at(
        env::temp_dir().join(format!("screen-renderer-build-{name}-{}", process::id())),
    );
    for script in SCRIPTS {
        folder.write(script, "run();\n");
    }
    folder.write("src/page/reader.ts", reader);
    let out = folder.0.join("out");
    fs::create_dir(&out).unwrap();
    let ended = ended(
        Command::new(env!("BUILD_SCRIPT"))
            .current_dir(&folder.0)
            .env("CARGO_MANIFEST_DIR", &folder.0)
            .env("OUT_DIR", &out),
    );
    Built { ended, folder }
}

fn reader_made_of(name: &str, reader: &str) -> String {
    let built = built_with(name, reader);
    assert!(built.ended.is_well, "{}", built.ended.said);
    built.script("reader.js")
}

#[test]
fn an_annotation_and_a_type_parameter_are_taken_out() {
    let script = reader_made_of(
        "annotation",
        "const first = <Item>(items: readonly Item[]): Item | undefined => items[0];",
    );
    assert_eq!(script, "const first = (items) => items[0];\n");
}

#[test]
fn a_declaration_leaves_no_statement() {
    let script = reader_made_of(
        "declaration",
        "interface A { b: string }\ntype C = A;\ndeclare const run: () => void;\nrun();",
    );
    assert_eq!(script, "run();\n");
}

#[test]
fn a_type_inside_a_value_is_taken_out() {
    let script = reader_made_of(
        "value",
        "const seen = new Map<string, number>();
         const sizes = { a: 1 } as const satisfies Record<string, number>;
         const last = [sizes].at(-1)!;",
    );
    assert_eq!(
        script,
        "const seen = new Map();\nconst sizes = { a: 1 };\nconst last = [sizes].at(-1);\n"
    );
}

#[test]
fn a_text_that_is_no_typescript_ends_the_build_with_the_name_of_its_file() {
    let built = built_with("no-typescript", "const = ;");
    assert!(!built.ended.is_well);
    assert!(
        built
            .ended
            .said
            .contains("src/page/reader.ts is no TypeScript")
    );
    assert!(!built.folder.0.join("out/reader.js").exists());
}

#[test]
fn a_name_that_is_declared_twice_ends_the_build_with_the_name_of_its_file() {
    let built = built_with("twice", "const a = 1; const a = 2;");
    assert!(!built.ended.is_well);
    assert!(
        built
            .ended
            .said
            .contains("src/page/reader.ts would be refused by an engine")
    );
    assert!(!built.folder.0.join("out/reader.js").exists());
}

#[test]
fn a_type_that_cannot_be_taken_out_ends_the_build_with_the_name_of_its_file() {
    let built = built_with("kept", "namespace Kept {\n  export let one = 1;\n}");
    assert!(!built.ended.is_well);
    assert!(
        built
            .ended
            .said
            .contains("src/page/reader.ts keeps types that cannot be taken out")
    );
    assert!(!built.folder.0.join("out/reader.js").exists());
}

#[test]
fn each_script_is_a_file_that_runs_the_build_again() {
    let built = built_with("watched", "run();");
    let told = built.ended.said.lines().collect::<Vec<_>>();
    for script in SCRIPTS {
        let line = format!("cargo:rerun-if-changed={script}");
        assert!(told.contains(&line.as_str()), "{line}");
    }
}

#[test]
fn the_build_starts_git_and_no_other_program() {
    let modules = fs::read_dir(Path::new(ROOT).join("build")).unwrap();
    let code = modules
        .map(|module| fs::read_to_string(module.unwrap().path()).unwrap())
        .chain([text_of("build.rs")])
        .collect::<String>();
    let programs = code
        .split("Command::new(")
        .skip(1)
        .map(|after| after.split(')').next().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(programs, ["\"git\""]);
}

#[test]
fn the_javascript_is_in_the_folder_of_the_build_and_not_beside_the_source() {
    for script in ["reader.js", "same_for_both_builds.js", "what-appears.js"] {
        assert!(Path::new(env!("OUT_DIR")).join(script).is_file());
    }
    for folder in ["src/page", "tests/screens"] {
        let beside = fs::read_dir(Path::new(ROOT).join(folder)).unwrap();
        for file in beside {
            assert_ne!(file.unwrap().path().extension(), Some("js".as_ref()));
        }
    }
}

#[test]
fn the_binary_holds_the_built_text_of_the_scripts_of_the_page() {
    let binary = fs::read(env!("CARGO_BIN_EXE_screen-renderer")).unwrap();
    let binary = String::from_utf8_lossy(&binary);
    for script in ["reader.js", "same_for_both_builds.js"] {
        let text = fs::read_to_string(Path::new(env!("OUT_DIR")).join(script)).unwrap();
        assert!(binary.contains(&text), "{script}");
    }
}
