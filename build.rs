use std::env;
use std::path::Path;
use std::process::{Command, Stdio};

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

fn main() {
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
