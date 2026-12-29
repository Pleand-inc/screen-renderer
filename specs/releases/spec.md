# releases

## Purpose

States when a version of the program is released, which files a release holds, and how a person or a repository takes one of them.

## Requirements

### Requirement: A commit that reaches main is released under its version

A push to `main` SHALL start `.github/workflows/release.yml`, and nothing else starts it. The workflow SHALL publish one release, as the latest one, whose tag is `v` and the version of the package in `Cargo.toml`, at the pushed commit. The tag is made with the release and not before it.

#### Scenario: A push to main with a new version

- **WHEN** a commit whose version is new is pushed to `main`
- **THEN** one release more than before is there, it is the latest one, its tag is `v` and that version, and the tag names that commit

#### Scenario: What starts the workflow

- **WHEN** `.github/workflows/release.yml` is read
- **THEN** its one event is a push, and the one branch of that event is `main`

#### Scenario: What makes the tag

- **WHEN** the steps of `.github/workflows/release.yml` are read
- **THEN** the one step that writes to the repository is the one that publishes the release with its files

### Requirement: Only a new version is released

A version is new when it is three numbers with dots between them and is higher than the version of each tag that begins with `v`. The workflow SHALL look at that before it builds. For a version that is not new it SHALL fail, name the version, and change no release and no tag. Two runs of the workflow SHALL not go on at the same time.

#### Scenario: A version that is new

- **WHEN** the step that looks at the version runs with the version `0.10.0`, once where no tag is there and once where the tags are `v0.2.0` and `v0.9.1`
- **THEN** it ends with 0 both times

#### Scenario: A version that is not new

- **WHEN** the step runs where the tags are `v0.2.0` and `v0.9.1`, with each of the versions `0.9.1`, `0.2.0`, `0.3.0` and `1.0.0-rc.1`
- **THEN** each run ends with a status other than 0 and names the version

#### Scenario: Tags that cannot be read

- **WHEN** the step runs where the remote of the repository does not answer
- **THEN** it ends with a status other than 0

#### Scenario: What waits for the look

- **WHEN** the jobs of `.github/workflows/release.yml` are read
- **THEN** each job that builds needs the job of the step, the job that publishes needs each job that builds, and no other job may write to the repository

#### Scenario: A push while a release is built

- **WHEN** `.github/workflows/release.yml` is read
- **THEN** all its runs are of one group of concurrency, and a run that goes on is not cancelled

### Requirement: A pull request into main brings a new version

The job `check` of `.github/workflows/check.yml` SHALL run the same step for a pull request into `main`, and fail when it fails. For a pull request into another branch it does not run the step.

#### Scenario: The step of the check

- **WHEN** `.github/workflows/check.yml` and `.github/workflows/release.yml` are read
- **THEN** the job `check` holds the step with the same commands as the workflow of the release, under the one condition that the base of the pull request is `main`

### Requirement: A release holds the program for each system that has an engine

A release SHALL hold five files: `screen-renderer-darwin-arm64.tar.gz`, `screen-renderer-darwin-amd64.tar.gz`, `screen-renderer-linux-arm64.tar.gz`, `screen-renderer-linux-amd64.tar.gz` and `SHA256SUMS`. Each archive holds one file, the program `screen-renderer`, which can be executed. The release is not published when one of the four is missing.

#### Scenario: The files of a release

- **WHEN** the files of a release are listed
- **THEN** they are those five and no other

#### Scenario: The program of each archive

- **WHEN** each archive of a release is unpacked on its system and `screen-renderer --version` is run
- **THEN** the archive gave that one file, and the command ends with 0 and prints the version of the release and the commit of its tag

#### Scenario: A build that fails for one system

- **WHEN** the build for one of the four systems fails
- **THEN** no release and no tag of that version is there

### Requirement: A release tells the checksum of each archive

`SHA256SUMS` SHALL hold one line for each of the four archives, in the form that `shasum --algorithm 256 --check` reads.

#### Scenario: The archives of a release

- **WHEN** the files of a release are downloaded into one folder and `shasum --algorithm 256 --check SHA256SUMS` is run there
- **THEN** it ends with 0 and names the four archives

#### Scenario: An archive with another byte

- **WHEN** one byte of a downloaded archive is changed and the same command is run
- **THEN** it ends with a status other than 0 and names that archive

### Requirement: The README installs the program from a release

The section "Use" of `README.md` SHALL give, before the way to build the program, the commands that download the archive of the latest release for a system, compare it with `SHA256SUMS` and unpack it. An archive that differs from its checksum is not unpacked. The section SHALL name the four systems, and say that a release needs no Rust and that on Linux it needs the C library of Ubuntu 24.04 or a newer one.

#### Scenario: The commands of the README

- **WHEN** the commands of the README are run for each of the four systems after a release was published
- **THEN** the folder holds the `screen-renderer` of the archive of that system

#### Scenario: A download that differs from its checksum

- **WHEN** the commands of the README are run and the archive that arrives has another byte than the released one
- **THEN** they end with a status other than 0, and the folder holds no `screen-renderer`

#### Scenario: What the section says

- **WHEN** the section "Use" is read
- **THEN** the commands of the release stand before `cargo install`, and the section names the four systems, says that a release needs no Rust, and names Ubuntu 24.04
