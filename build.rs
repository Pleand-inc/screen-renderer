#[path = "build/without_types.rs"]
mod without_types;

use std::env;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

const SCRIPTS: [(&str, &str); 3] = [
    ("src/page", "reader"),
    ("src/page", "same_for_both_builds"),
    ("tests/screens", "what-appears"),
];

enum Failure {
    NoFolder(env::VarError),
    NotRead(PathBuf, io::Error),
    Refused(PathBuf, without_types::Failure),
    NotWritten(PathBuf, io::Error),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoFolder(cause) => write!(formatter, "cargo named no folder: {cause}"),
            Self::NotRead(path, cause) => {
                write!(formatter, "{} was not read: {cause}", path.display())
            }
            Self::Refused(path, cause) => write!(formatter, "{} {cause}", path.display()),
            Self::NotWritten(path, cause) => {
                write!(formatter, "{} was not written: {cause}", path.display())
            }
        }
    }
}

fn git(folder: &str, arguments: &[&str]) -> Option<String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(folder)
        .args(arguments)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8(output.stdout).ok()?;
    let text = text.trim();
    if text.is_empty() {
        None
    } else {
        Some(text.to_string())
    }
}

fn write_the_scripts() -> Result<(), Failure> {
    println!("cargo:rerun-if-changed=build/without_types.rs");
    let built = PathBuf::from(env::var("OUT_DIR").map_err(Failure::NoFolder)?);
    for (folder, name) in SCRIPTS {
        let source = Path::new(folder).join(format!("{name}.ts"));
        println!("cargo:rerun-if-changed={}", source.display());
        let text = match fs::read_to_string(&source) {
            Ok(text) => text,
            Err(cause) => return Err(Failure::NotRead(source, cause)),
        };
        let script = match without_types::without_types(&text) {
            Ok(script) => script,
            Err(cause) => return Err(Failure::Refused(source, cause)),
        };
        let written = built.join(format!("{name}.js"));
        if let Err(cause) = fs::write(&written, script) {
            return Err(Failure::NotWritten(written, cause));
        }
    }
    Ok(())
}

fn tell_the_path_of_this_program() {
    if let Ok(program) = env::current_exe() {
        println!("cargo:rustc-env=BUILD_SCRIPT={}", program.display());
    }
}

fn main() -> ExitCode {
    tell_the_commit();
    tell_the_path_of_this_program();
    match write_the_scripts() {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => {
            eprintln!("{failure}");
            ExitCode::FAILURE
        }
    }
}

fn tell_the_commit() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=SCREEN_RENDERER_COMMIT");
    let folder = env::var("CARGO_MANIFEST_DIR").unwrap_or_else(|_| ".".to_string());
    let top = git(&folder, &["rev-parse", "--show-toplevel"]);
    let own = top
        .as_deref()
        .is_some_and(|top| Path::new(top) == Path::new(&folder));
    if own && let Some(git_dir) = git(&folder, &["rev-parse", "--absolute-git-dir"]) {
        println!("cargo:rerun-if-changed={git_dir}/HEAD");
        println!("cargo:rerun-if-changed={git_dir}/logs/HEAD");
    }
    let commit = env::var("SCREEN_RENDERER_COMMIT")
        .ok()
        .filter(|commit| !commit.trim().is_empty())
        .or_else(|| {
            if own {
                git(
                    &folder,
                    &["rev-parse", "--verify", "--quiet", "HEAD^{commit}"],
                )
            } else {
                None
            }
        })
        .unwrap_or_else(|| "of no named commit".to_string());
    println!("cargo:rustc-env=SCREEN_RENDERER_COMMIT={}", commit.trim());
}
