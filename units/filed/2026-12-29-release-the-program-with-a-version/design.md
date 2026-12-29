# Design

## Context

- `Cargo.toml` gives the version `0.1.0`. `src/main.rs` prints it with the commit that `build.rs` reads from git, and the materials hold it as the version of the tool. No tag and no release is there on 2026-12-29.
- The spec `engine` names an engine for macOS on arm64 and x64 and for Linux on x64 and arm64.
- `node code-checks/scripts/check-workflows.ts` refuses a job whose runner is not one label that it can read, so a matrix of runners is refused. It takes each allowed runner with a flag `--runner` of its own.
- A program that a person downloads with a browser on macOS carries the quarantine mark and is blocked without a signature of a Developer ID. `curl` and `tar` leave no such mark: on 2026-12-29 an archive of a release on GitHub was downloaded and unpacked with them on macOS 27.2, and neither the archive nor a file of it carried `com.apple.quarantine`.
- The change touches the level Architecture of design: who owns the version, and what is there when a release stops halfway.

## Decisions

### The version is the one of `Cargo.toml`, and the change that is released raises it

- Reason: the program and its materials tell that version already, so the tag, the archive and `--version` agree without a change of the program. Whoever raises it can say with the number whether a caller has to change something.
- Rejected: a version that counts the commits. It needs no hand, but the program would have to be told it at the build, and the number says nothing of what changed.
- Cost: a pull request into `main` that forgot the version fails, and a commit that raises it follows.

### A version is new only when it is higher than each released one

- Reason: a repository writes a version and a checksum down, so the files of a released version never change. With one rule for a repeated and for a lower version, the release that was made last is also the highest, and `latest` means both.
- Three numbers and nothing after them. Reason: `sort -V` puts `1.0.0-rc.1` after `1.0.0`, and no use for a version before a release was found.
- Cost: an older version gets no fix of its own. Who needs the fix takes the newest version.
- Cost: two pull requests into `main` that are open at once with one version both pass, and the release of the second fails after its merge. The failed run says so, and the next merge brings a higher version.

### A push to `main` starts the release

- Reason: `main` takes changes only through a pull request from `develop`, which a person asks for as the release. A second act to start the workflow could be forgotten, and `main` and the latest release would differ.
- Rejected: a start by hand. A push of a tag, which is that second act.

### One release is made at a time

- All runs are of one group of concurrency, and a run that goes on is not cancelled.
- Reason: a second run then looks at the tags after the first one published.
- Cost: GitHub keeps one waiting run of a group, so of three merges within the time of one release the second gets none. Its changes are in the release of the third.

### The tests are not run again

- Reason: the check of the pull request ran them on what the merge gives.
- Cost: the check runs on Linux on x64 alone, as before, so the programs for the three other systems are tried with `--version` only.

### Three jobs build, and one publishes

- One job on macOS builds both programs for macOS, and a job on each kind of Linux builds one. The job that publishes needs all of them and is the only one that may write to the repository.
- Reason: a program is run once on the system that it is for before it is published, and a build that fails leaves no release. `gh release create` with files makes a draft, adds the files and publishes it then, and GitHub makes the tag when the draft is published. This is a reading of the manual of `gh`; the first release shows it.
- Rejected: building for Linux on arm64 from x64, which needs a linker for it and cannot run what it built.
- Cost: the programs for Linux need the C library of Ubuntu 24.04 or a newer one, which the README says. The program for Intel runs under Rosetta in that job, and not on a Mac with an Intel processor.

### The names of the archives hold no version

- Reason: `releases/latest/download/<name>` of GitHub then gives the newest archive under an address that does not change, and `releases/download/v<version>/<name>` gives a fixed one. A repository writes the version and the checksum, and a person needs neither.
- Rejected: the version in the name, with which the README could not give an address of the latest release.

### Checksums and no signature

- Reason: a repository that takes a release writes the checksum into a file of its own, and a changed archive then differs from it. `SHA256SUMS` stands beside the archives, so for a person it shows a broken download and not an exchanged release.
- Rejected for now: a certificate of Apple, which only a download with a browser needs, and the README downloads with `curl`.

## Scenario review

Searched: 6 requirements with 13 scenarios. The run returned 22 clauses, 8 of them not shown (3 of them in part), and 7 behaviors.

Ended: 2026-12-29T06:36:50Z

Cut:

- Nothing was cut. The delta makes the new spec `releases`. It was written with one behavior for each requirement and one alternative for each scenario.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| "publish one release", the count | | "A push to main with a new version" counts the releases |
| A later release is not the latest one, or a lower version or one such as `0.3.0-rc.1` is | "as the latest one", and "A version is new when it is three numbers ... and is higher": a repository writes a version down and follows the newest, as the decision on new versions says | "A push to main with a new version", "A version that is not new" |
| "leave the release of that version as it is" | | "What makes the tag": one step writes, and "What waits for the look": it comes after the look |
| A second push with the same version replaces the files of the first | "Two runs of the workflow SHALL not go on at the same time" | "A push while a release is built" |
| A tag stays without a release and blocks its version | "The tag is made with the release and not before it" | "What makes the tag" |
| The names and the number of the archives, and `SHA256SUMS` | | "The files of a release" |
| "Each archive holds one file" | | "The program of each archive" |
| A program for Linux that does not start on an older one | "on Linux it needs the C library of Ubuntu 24.04 or a newer one" | "What the section says" |
| The three systems that the scenario of the README did not name | | "The commands of the README" |
| "compare it with `SHA256SUMS`", and an archive that differs is unpacked all the same | "An archive that differs from its checksum is not unpacked" | "A download that differs from its checksum" |
| "say that a release needs no Rust" | | "What the section says" |
| `cargo install` stands before the release | "before the way to build the program", as the proposal says | "What the section says" |

Asked:

- None.

Dropped:

- A pull request whose check passed before another merge released its version. The run of the release then fails, as "Only a new version is released" says, and the cost stands under the decision on new versions.
- A program for macOS that does not start on an older macOS. The compiler sets the oldest one and not the runner, so it is the same as for a build from source.

Not searched: what this section names as added, and the scenario "Tags that cannot be read".
