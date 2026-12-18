use std::env;
use std::fmt;
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use miniz_oxide::inflate::{DecompressError, decompress_to_vec};
use rawzip::{CompressionMethod, ZipArchive};
use sha2::{Digest, Sha256};

use crate::unfinished::{self, Unfinished};

pub const VERSION: &str = "159.0.8154.112";

const NAME: &str = "chrome-headless-shell";

const HOST: &str = "https://storage.googleapis.com/chrome-for-testing-public";

const LONGEST_SILENCE: Duration = Duration::from_mins(1);

const FOLDER_OF_THE_CACHE: &str = "SCREEN_RENDERER_CACHE";

#[derive(Debug)]
pub enum Failure {
    NoSystem { system: String, processor: String },
    NoHome,
    NotDownloaded(String),
    NotStarted(io::Error),
    AnotherSum(String),
    NotAnArchive(rawzip::Error),
    NotUnpacked(DecompressError),
    AnotherCompression(CompressionMethod),
    NotKept(PathBuf, io::Error),
    Folder(unfinished::Failure),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Self::NoSystem { system, processor } = self {
            return write!(formatter, "there is no engine for {system} on {processor}");
        }
        write!(
            formatter,
            "the engine {NAME} {VERSION} cannot be installed: "
        )?;
        match self {
            Self::NoSystem { .. } => Ok(()),
            Self::NoHome => write!(
                formatter,
                "neither `HOME` nor `{FOLDER_OF_THE_CACHE}` names a folder"
            ),
            Self::NotDownloaded(cause) => write!(formatter, "the download failed: {cause}"),
            Self::NotStarted(cause) => write!(formatter, "`curl` cannot be started: {cause}"),
            Self::AnotherSum(sum) => {
                write!(
                    formatter,
                    "the SHA-256 of the archive is another one: {sum}"
                )
            }
            Self::NotAnArchive(cause) => write!(formatter, "the archive cannot be read: {cause}"),
            Self::NotUnpacked(cause) => {
                write!(formatter, "the archive cannot be unpacked: {cause}")
            }
            Self::AnotherCompression(method) => {
                write!(
                    formatter,
                    "the archive is compressed in another way: {method:?}"
                )
            }
            Self::NotKept(path, cause) => {
                write!(formatter, "`{}` cannot be written: {cause}", path.display())
            }
            Self::Folder(cause) => cause.fmt(formatter),
        }
    }
}

#[derive(Debug)]
pub struct Archive {
    platform: &'static str,
    address: String,
    sum: &'static str,
    longest_silence: Duration,
}

pub fn archive_for(system: &str, processor: &str) -> Result<Archive, Failure> {
    let (platform, sum) = match (system, processor) {
        ("macos", "aarch64") => (
            "mac-arm64",
            "8f64b835cbc04ab0a6f6cf014fcf5b1acd97bc386045e96d5e3d8fddc9714a54",
        ),
        ("macos", "x86_64") => (
            "mac-x64",
            "07deeee4d25bd2e561f7c5c215dd777e0d691f2088956f73d473323a8d3075a8",
        ),
        ("linux", "x86_64") => (
            "linux64",
            "698e182d4e1144476a76e1453057a7cd8b4a5532270ff8813942df620b02a802",
        ),
        ("linux", "aarch64") => (
            "linux-arm64",
            "c9133d3f2ab193c266b6b5611e65d30813c8168896e15d00440df4030757bd00",
        ),
        (_, _) => {
            return Err(Failure::NoSystem {
                system: system.to_string(),
                processor: processor.to_string(),
            });
        }
    };
    Ok(Archive {
        platform,
        address: format!("{HOST}/{VERSION}/{platform}/{NAME}-{platform}.zip"),
        sum,
        longest_silence: LONGEST_SILENCE,
    })
}

fn cache_of(system: &str, variable: impl Fn(&str) -> Option<PathBuf>) -> Result<PathBuf, Failure> {
    if let Some(folder) = variable(FOLDER_OF_THE_CACHE) {
        return Ok(folder);
    }
    let home = variable("HOME").ok_or(Failure::NoHome)?;
    let caches = if system == "macos" {
        "Library/Caches"
    } else {
        ".cache"
    };
    Ok(home.join(caches).join("screen-renderer"))
}

fn folder_in_the_environment(name: &str) -> Option<PathBuf> {
    env::var_os(name)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

impl Archive {
    fn folder_in(&self, cache: &Path) -> PathBuf {
        cache.join(format!("{VERSION}-{}", self.platform))
    }

    fn program_in(&self, cache: &Path) -> PathBuf {
        self.folder_in(cache)
            .join(format!("{NAME}-{}", self.platform))
            .join(NAME)
    }

    fn install_in(&self, cache: &Path) -> Result<(), Failure> {
        let unfinished = Unfinished::beside(&self.folder_in(cache)).map_err(Failure::Folder)?;
        let kept = self
            .downloaded()
            .and_then(|bytes| unpack(&bytes, &unfinished.result()));
        if let Err(failure) = kept {
            unfinished.discard().map_err(Failure::Folder)?;
            return Err(failure);
        }
        match unfinished.finish() {
            Err(_) if self.program_in(cache).exists() => Ok(()),
            finished => finished.map_err(Failure::Folder),
        }
    }

    fn downloaded(&self) -> Result<Vec<u8>, Failure> {
        let silence = self.longest_silence.as_secs().to_string();
        let mut curl = Command::new("curl")
            .args(["--fail", "--silent", "--show-error", "--location"])
            .args(["--connect-timeout", &silence])
            .args(["--speed-limit", "1", "--speed-time", &silence])
            .arg(&self.address)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(Failure::NotStarted)?;
        let mut bytes = Vec::new();
        let read = match curl.stdout.take() {
            Some(mut output) => output.read_to_end(&mut bytes),
            None => Ok(0),
        };
        let ended = curl.wait_with_output().map_err(Failure::NotStarted)?;
        read.map_err(Failure::NotStarted)?;
        if !ended.status.success() {
            let said = String::from_utf8_lossy(&ended.stderr).trim().to_string();
            return Err(Failure::NotDownloaded(said));
        }
        let sum = sum_of(&bytes);
        if sum == self.sum {
            Ok(bytes)
        } else {
            Err(Failure::AnotherSum(sum))
        }
    }
}

fn sum_of(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest
        .iter()
        .flat_map(|byte| [byte >> 4, byte & 15])
        .filter_map(|digit| char::from_digit(digit.into(), 16))
        .collect()
}

fn unpack(bytes: &[u8], folder: &Path) -> Result<(), Failure> {
    let archive = ZipArchive::from_slice(bytes).map_err(Failure::NotAnArchive)?;
    let mut entries = archive.entries();
    while let Some(entry) = entries.next_entry().map_err(Failure::NotAnArchive)? {
        let path = entry
            .file_path()
            .try_normalize()
            .map_err(Failure::NotAnArchive)?;
        if path.is_dir() {
            continue;
        }
        let path = folder.join(path.as_str());
        let held = archive
            .get_entry(entry.wayfinder())
            .map_err(Failure::NotAnArchive)?;
        let content = match entry.compression_method() {
            CompressionMethod::STORE => held.data().to_vec(),
            CompressionMethod::DEFLATE => {
                decompress_to_vec(held.data()).map_err(Failure::NotUnpacked)?
            }
            other => return Err(Failure::AnotherCompression(other)),
        };
        keep(&path, &content).map_err(|cause| Failure::NotKept(path, cause))?;
    }
    Ok(())
}

fn keep(path: &Path, content: &[u8]) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    fs::write(path, content)?;
    if path.file_name().is_some_and(|name| name == NAME) {
        let_run(path)?;
    }
    Ok(())
}

#[cfg(unix)]
fn let_run(path: &Path) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(0o755))
}

#[cfg(not(unix))]
fn let_run(_: &Path) -> io::Result<()> {
    Ok(())
}

fn engine_in(cache: &Path, archive: &Archive) -> Result<PathBuf, Failure> {
    let program = archive.program_in(cache);
    if !program.exists() {
        eprintln!(
            "downloading the engine {NAME} {VERSION} from {}",
            archive.address
        );
        archive.install_in(cache)?;
    }
    Ok(program)
}

pub fn installed_engine() -> Result<PathBuf, Failure> {
    let archive = archive_for(env::consts::OS, env::consts::ARCH)?;
    engine_in(
        &cache_of(env::consts::OS, folder_in_the_environment)?,
        &archive,
    )
}

#[cfg(test)]
mod tests {
    use std::io::Write;
    use std::net::TcpListener;
    use std::process;
    use std::thread;

    use super::{
        Archive, Duration, Failure, NAME, Path, PathBuf, VERSION, archive_for, cache_of, engine_in,
        fs, sum_of,
    };

    fn archive_at(address: String, sum: &'static str) -> Archive {
        Archive {
            platform: "test",
            address,
            sum,
            longest_silence: Duration::from_secs(1),
        }
    }

    fn folder_of_the_test(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("archive-{name}-{}", process::id()));
        if folder.exists() {
            fs::remove_dir_all(&folder).unwrap();
        }
        fs::create_dir(&folder).unwrap();
        folder
    }

    fn zip() -> Vec<u8> {
        let mut bytes = Vec::new();
        let mut archive = rawzip::ZipArchiveWriter::new(&mut bytes);
        for (name, content) in [
            (format!("{NAME}-test/{NAME}"), "engine"),
            (format!("{NAME}-test/a/b"), "b"),
        ] {
            let (mut entry, config) = archive.new_file(&name).start().unwrap();
            let mut writer = config.wrap(&mut entry);
            writer.write_all(content.as_bytes()).unwrap();
            let (_, descriptor) = writer.finish().unwrap();
            entry.finish(descriptor).unwrap();
        }
        archive.finish().unwrap();
        bytes
    }

    fn leaked(text: String) -> &'static str {
        Box::leak(text.into_boxed_str())
    }

    fn files_in(folder: &Path) -> usize {
        fs::read_dir(folder).unwrap().count()
    }

    #[test]
    fn each_system_that_is_named_has_an_archive_of_its_own() {
        let mut sums = Vec::new();
        for (system, processor, platform) in [
            ("macos", "aarch64", "mac-arm64"),
            ("macos", "x86_64", "mac-x64"),
            ("linux", "x86_64", "linux64"),
            ("linux", "aarch64", "linux-arm64"),
        ] {
            let archive = archive_for(system, processor).unwrap();
            let ending = format!("/{VERSION}/{platform}/chrome-headless-shell-{platform}.zip");
            assert!(archive.address.ends_with(&ending), "{}", archive.address);
            assert_eq!(archive.sum.len(), 64);
            assert!(!sums.contains(&archive.sum));
            sums.push(archive.sum);
        }
    }

    #[test]
    fn a_system_that_is_not_named_is_refused_by_its_name() {
        let refusal = archive_for("windows", "x86_64").unwrap_err().to_string();
        assert_eq!(refusal, "there is no engine for windows on x86_64");
    }

    #[test]
    fn the_cache_stands_in_the_folder_of_the_system_or_in_the_one_that_is_named() {
        let home = |name: &str| (name == "HOME").then(|| PathBuf::from("/home"));
        let named = |name: &str| Some(PathBuf::from(format!("/{name}")));
        assert_eq!(
            cache_of("macos", home).unwrap(),
            Path::new("/home/Library/Caches/screen-renderer")
        );
        assert_eq!(
            cache_of("linux", home).unwrap(),
            Path::new("/home/.cache/screen-renderer")
        );
        assert_eq!(
            cache_of("macos", named).unwrap(),
            Path::new("/SCREEN_RENDERER_CACHE")
        );
        assert!(matches!(cache_of("linux", |_| None), Err(Failure::NoHome)));
    }

    #[test]
    fn an_engine_is_installed_once_beside_one_of_another_version() {
        let folder = folder_of_the_test("once");
        let cache = folder.join("cache");
        fs::create_dir_all(cache.join("1.0-test")).unwrap();
        fs::write(folder.join("a.zip"), zip()).unwrap();
        let archive = archive_at(
            format!("file://{}/a.zip", folder.display()),
            leaked(sum_of(&zip())),
        );
        let program = engine_in(&cache, &archive).unwrap();
        assert_eq!(fs::read_to_string(&program).unwrap(), "engine");
        let seen = program.parent().unwrap().join("a/b");
        assert_eq!(fs::read_to_string(seen).unwrap(), "b");
        fs::remove_file(folder.join("a.zip")).unwrap();
        assert_eq!(engine_in(&cache, &archive).unwrap(), program);
        assert_eq!(files_in(&cache), 2);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn an_archive_with_another_sum_leaves_no_engine() {
        let folder = folder_of_the_test("sum");
        let mut other = zip();
        other[60] ^= 1;
        fs::write(folder.join("a.zip"), &other).unwrap();
        let archive = archive_at(
            format!("file://{}/a.zip", folder.display()),
            leaked(sum_of(&zip())),
        );
        let refusal = engine_in(&folder.join("cache"), &archive)
            .unwrap_err()
            .to_string();
        assert!(
            refusal.contains(VERSION) && refusal.contains("SHA-256"),
            "{refusal}"
        );
        assert_eq!(files_in(&folder.join("cache")), 0);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_host_that_cannot_be_reached_and_one_that_falls_silent_leave_no_engine() {
        let folder = folder_of_the_test("silent");
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let silent = format!("http://{}/a.zip", listener.local_addr().unwrap());
        let host = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream
                .write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 1000\r\n\r\nhalf")
                .unwrap();
            thread::sleep(Duration::from_secs(5));
        });
        for address in ["http://127.0.0.1:1/a.zip".to_string(), silent] {
            let archive = archive_at(address, "");
            let refusal = engine_in(&folder.join("cache"), &archive)
                .unwrap_err()
                .to_string();
            assert!(
                refusal.contains(VERSION) && refusal.contains("the download failed: curl"),
                "{refusal}"
            );
            assert_eq!(files_in(&folder.join("cache")), 0);
        }
        host.join().unwrap();
        fs::remove_dir_all(folder).unwrap();
    }
}
