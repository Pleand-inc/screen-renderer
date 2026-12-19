# engine

## Purpose

The engine is the program that draws the screens. The tool holds one version of it, and keeps it out of the sight of the person at the computer and away from the network.

## Requirements

### Requirement: The tool draws with the one version of the engine that it names

The tool SHALL draw with `chrome-headless-shell` in the version that its code names. When its cache does not hold that version, `compare` SHALL say that it downloads it, and download it before it compares. `screen-renderer install` SHALL do the same without a comparison. An engine of another version SHALL stay in the cache as it is.

#### Scenario: The first run and the second

- **WHEN** `screen-renderer install` is run twice with an empty cache
- **THEN** the first run says that it downloads the version, and the second downloads nothing and says where the engine is

#### Scenario: A comparison without the engine

- **WHEN** `compare` is run with a cache that holds another version alone
- **THEN** it says that it downloads the version that the code names, a screen that writes the version of the browser shows that one, and the cache holds both

### Requirement: The engine is kept in a cache folder of the user

The cache SHALL be `~/Library/Caches/screen-renderer` on macOS and `~/.cache/screen-renderer` on Linux, or the folder that `SCREEN_RENDERER_CACHE` names.

#### Scenario: Each place

- **WHEN** the place of the cache is asked for on macOS, on Linux, and with `SCREEN_RENDERER_CACHE` set
- **THEN** the answers are these three places

### Requirement: An engine that did not arrive whole is never drawn with

The tool SHALL take an engine as installed only when the SHA-256 of its archive is the one that the code names and the archive was unpacked to its end. When the archive cannot be downloaded, sends no byte for 60 seconds or has another SHA-256, the command SHALL end with the status 1, name the version and the reason, and leave no engine of that version in the cache.

#### Scenario: Another archive

- **WHEN** the host answers with an archive in which one byte differs
- **THEN** the command ends with 1, names the version and says that the SHA-256 is another one, and the cache holds no engine of that version

#### Scenario: A host that cannot be reached, and one that falls silent

- **WHEN** the cache is empty, and the host cannot be reached, and in a second run sends half of the archive and then nothing
- **THEN** each run ends with 1 and names the version and the reason, and the cache holds no engine of that version

#### Scenario: A download that was cut off

- **WHEN** the command is killed while it downloads and again while it unpacks, and `install` is run after each
- **THEN** each later run downloads the engine anew and installs it

#### Scenario: Two runs at once

- **WHEN** two runs of `install` start at once with an empty cache
- **THEN** both end with 0, and the engine in the cache starts

### Requirement: A system without an engine is refused

The tool SHALL name an engine for macOS on arm64 and x64 and for Linux on x64 and arm64. On another system the command SHALL end with the status 1 and name the system.

#### Scenario: Each system that is named

- **WHEN** the engine is asked for on each of the four systems
- **THEN** each answer is an archive of its own with its SHA-256

#### Scenario: A system that is not named

- **WHEN** the engine is asked for on Windows on x64
- **THEN** the command ends with 1 and names the system

### Requirement: The engine shows nothing to a person

While it runs, the engine SHALL open no window, put no icon into the Dock, ask for no permission, play no sound and listen on no port.

#### Scenario: What appears while pictures are taken

- **WHEN** pictures are taken on macOS of screens that ask for the place of the computer, for its camera and to send notifications, and the windows with those of the system, the programs of the Dock and the ports that are listened on are listed every second
- **THEN** no list holds one of the engine, and no window that asks for a permission

#### Scenario: A screen that plays a sound

- **WHEN** a screen plays a sound as it loads
- **THEN** the engine was started without sound, and the screen is compared

### Requirement: Each load of a screen starts clean

Each load SHALL begin with the cookies of its scene alone and with empty storage. The engine SHALL neither read nor write a profile of a browser of the user.

#### Scenario: A screen that counts its visits

- **WHEN** a screen counts its visits in a cookie and in `localStorage` and writes both, and is loaded in both builds and twice in each, and another screen of its scene writes both too
- **THEN** it writes 1 and 1 at each load, and the other screen writes neither

#### Scenario: Where the engine writes

- **WHEN** a comparison has ended
- **THEN** the engine was given a folder of its own for its profile, and that folder is gone

### Requirement: The engine reaches the hosts of the two apps alone

Neither a screen nor the engine itself SHALL reach a host other than those of the two apps. Another port of such a host is reached, since an app may ask a server of its own there.

#### Scenario: A screen that asks another host

- **WHEN** the apps stand at 127.0.0.1, and a screen holds a picture of another IP address and a script of a name outside of the computer
- **THEN** neither is asked for, and the screen is compared as it is drawn without them

#### Scenario: A screen that asks another port

- **WHEN** the apps stand at 127.0.0.1 and a screen asks another port of it for a word
- **THEN** the word is in its picture

#### Scenario: The connections of the engine

- **WHEN** the connections of the engine are listed every second while pictures are taken
- **THEN** each goes to one of the two apps

### Requirement: The sandbox is left out only when it is asked for

The engine SHALL run in its sandbox, unless the command is given `--no-sandbox`. When the engine ends at its start, the command SHALL end with the status 1 and print what the engine said.

#### Scenario: A system that gives no sandbox

- **WHEN** the engine ends at its start with a word on its sandbox
- **THEN** the command ends with 1, prints that word, and names `--no-sandbox`

#### Scenario: The flag

- **WHEN** the command is given `--no-sandbox`, and is not
- **THEN** the engine is started without its sandbox in the first run alone

### Requirement: An engine that ends during a run is started anew

When an engine ends while it draws a screen, the tool SHALL start another, and that load SHALL count as one that gave no picture.

#### Scenario: An engine that is killed once

- **WHEN** the engine is killed while it draws a screen
- **THEN** that screen and those after it are compared, and the command ends with 0

#### Scenario: A screen that ends each engine

- **WHEN** one screen ends the engine at each load
- **THEN** that screen is named as not compared, and the others are compared
