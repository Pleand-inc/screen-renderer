# command

## Purpose

The command takes a request that names two running builds of a web app and the screens to compare, and writes one folder with what differs.

## Requirements

### Requirement: The command compares what the request names

`screen-renderer compare <request> --out <folder>` SHALL read the request, a JSON file, and compare each screen that it names in each look that it names. The request holds the origin of the app `before` and of the app `after`; the looks, each with a name, a width, a height, whether it has a touch screen and its color scheme, `light` or `dark`; the scenes, each with a name and the cookies that its screens are loaded with; and the screens, each with an address, a scene, and whether it stands in the build before and in the build after. A look SHALL change nothing else: each is drawn with one pixel of the picture for one of the page, and with the user agent of the engine.

#### Scenario: Two scenes and two looks

- **WHEN** a request names the address `/` in the scenes `first` and `filled`, whose cookies make the app draw another word, and the looks `wide` of 1440 and `narrow` of 360 pixels, and the word of `filled` differs between the builds
- **THEN** the change is told for `/` in the scene `filled` at `wide` and at `narrow`, and none in the scene `first`

#### Scenario: A look with a touch screen and the dark scheme

- **WHEN** the app draws a word only under a coarse pointer and another only in the dark color scheme, and the request names a look that has a touch screen and is light, and one that has none and is dark
- **THEN** the picture of the first look shows the first word alone, and that of the second the second word alone

#### Scenario: The height of a look

- **WHEN** a screen draws a box as high as the window, and the request names a look that is 900 pixels high
- **THEN** its picture shows the box 900 pixels high

#### Scenario: What the app is told of a look

- **WHEN** a screen writes the density of its pixels and its user agent, and the request names a look of 360 pixels with a touch screen and one of 1440 without
- **THEN** it writes the density 1 and the same user agent in both

#### Scenario: Where a screen stands

- **WHEN** the request says of one screen that it stands in the build after alone, and both builds answer its address
- **THEN** the build before is not asked for it, and it is told as new

#### Scenario: An address with a query

- **WHEN** a screen of the request has the address `/list?page=2`
- **THEN** that address is loaded from the origin of each build

### Requirement: A request that cannot be used is refused

The command SHALL refuse a request that is no JSON, lacks a part, holds a part that it does not know, holds a value that cannot be used, names no look or no screen, names a scene that it does not hold, gives two looks or two scenes one name, names one address twice in one scene, or names a screen that stands in neither build. It SHALL name the part, write nothing and start no engine.

#### Scenario: Each fault of the shape

- **WHEN** the command is run with a request for each of these faults
- **THEN** each run ends with the status 1 and names the part, and no folder is written and no engine starts

#### Scenario: Each value that cannot be used

- **WHEN** the command is run with a request in which a width is 0, one in which a height is 20,000, one in which an origin is `localhost`, one in which an origin has a path, and one in which an address does not begin with `/`
- **THEN** each run ends with the status 1 and names the part, and no engine starts

### Requirement: The folder is written whole or not at all

The command SHALL write `materials.json`, `cuts` and `pictures` into the folder that `--out` names. Before it starts the engine, it SHALL refuse a folder that exists and holds something, a file, and a place that it cannot write to. When the run ends without a comparison, the folder SHALL not be there.

#### Scenario: A run with a change

- **WHEN** a run tells a change
- **THEN** the folder holds `materials.json`, the cuts of the change in `cuts` and its whole pictures in `pictures`

#### Scenario: Each place that is refused

- **WHEN** `--out` names a folder that holds a file, a file, and a folder inside one that cannot be written to
- **THEN** each run ends with the status 1 and names the place, no engine starts, and what was there is as it was

#### Scenario: A run that fails after it took pictures

- **WHEN** the app after stops answering while the pictures are taken
- **THEN** the command ends with the status 1, names the origin of that app, and the folder of `--out` is not there

#### Scenario: An app that does not run

- **WHEN** nothing answers at the origin of the app before
- **THEN** the command ends with the status 1 and names that origin, and the folder of `--out` is not there

#### Scenario: No change

- **WHEN** no screen differs
- **THEN** the folder holds `materials.json` with no change, and no picture and no cut

### Requirement: The status and the output say how a run ended

The command SHALL end with 0 when it compared, also when it tells changes, with 1 when it refused or failed, and with 2 when it was called wrongly. A run that could compare none of the screens that stand in both builds SHALL fail, and name the reason of the first. After a comparison the command SHALL print the number of the screens that were compared, of the changes, of the screens that are new, gone and not compared, and the path of `materials.json`. A screen that was not compared in one of its looks counts as not compared, and as nothing else. `screen-renderer --version` SHALL print the version of the program, the commit that it was built from and the version of the engine.

#### Scenario: A run that tells changes

- **WHEN** two of three screens changed, a fourth cannot be compared in one of two looks, and a fifth in none
- **THEN** the command ends with 0 and prints 3 compared, the number of changes, 0 new, 0 gone, 2 not compared and the path of `materials.json`

#### Scenario: A run that compared nothing

- **WHEN** each screen of the request answers with 500
- **THEN** the command ends with 1 and names the first screen and its status

#### Scenario: A wrong call

- **WHEN** the command is run without `--out`, with a flag that it does not know, and without a word
- **THEN** each run ends with 2 and prints how the command is called

#### Scenario: The version

- **WHEN** `screen-renderer --version` is run
- **THEN** it prints the version, the commit and the version of the engine, and ends with 0

### Requirement: A run that ends leaves no process

When the command ends, is stopped by a signal or is killed, no process that it started SHALL run on.

#### Scenario: Each end

- **WHEN** the command ends by itself, is stopped with SIGINT and with SIGTERM, and is killed with SIGKILL while it takes pictures
- **THEN** a second after each end no engine that it started runs

### Requirement: What a killed run was writing is cleared by the next

A run SHALL write into a folder beside that of `--out`, whose name begins with that name and ends with `.unfinished`, and give it the name of `--out` at its end. A later run with the same `--out` SHALL clear such a folder of a run that has ended, and leave one into which another run still writes.

#### Scenario: A run after one that was killed

- **WHEN** the command is killed with SIGKILL while it takes pictures, and is run again with the same `--out`
- **THEN** after the first run the folder of `--out` is not there and one that ends with `.unfinished` is, and after the second the folder of `--out` is there and none that ends with `.unfinished`

#### Scenario: Two runs with one folder

- **WHEN** a second run with the same `--out` starts while the first takes pictures
- **THEN** the run that ends first writes the folder whole, and the other ends with the status 1, names the folder and leaves it as it is
