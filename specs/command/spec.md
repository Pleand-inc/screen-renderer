# command

## Purpose

The command takes a request that names two running builds of a web app and the screens to compare, and writes one folder with what differs.

## Requirements

### Requirement: The command compares what the request names

`screen-renderer compare <request> --out <folder>` SHALL read the request, a JSON file, and compare each screen that it names in each look that it names. The request holds the origin of the app `before` and of the app `after`; the looks, each with a name, a width, a height, whether it has a touch screen and its color scheme, `light` or `dark`; the scenes, each with a name and the cookies that its screens are loaded with; and the screens, each with an address, a scene, and whether it stands in the build before and in the build after. A look MAY hold `grows`, a step in pixels: it is then a look that grows, whose window is made higher than its height by whole steps, and a look without it is drawn at its height. A look SHALL change nothing else: each is drawn with one pixel of the picture for one of the page, and with the user agent of the engine.

#### Scenario: Two scenes and two looks

- **WHEN** a request names the address `/` in the scenes `first` and `filled`, whose cookies make the app draw another word, and the looks `wide` of 1440 and `narrow` of 360 pixels, and the word of `filled` differs between the builds
- **THEN** the change is told for `/` in the scene `filled` at `wide` and at `narrow`, and none in the scene `first`

#### Scenario: A look with a touch screen and the dark scheme

- **WHEN** the app draws a word only under a coarse pointer and another only in the dark color scheme, and the request names a look that has a touch screen and is light, and one that has none and is dark
- **THEN** the picture of the first look shows the first word alone, and that of the second the second word alone

#### Scenario: The height of a look

- **WHEN** a screen draws a box as high as the window, and the request names a look that is 900 pixels high
- **THEN** its picture shows the box 900 pixels high

#### Scenario: The width of a look

- **WHEN** a screen draws a box as wide as the window, and the request names a look that is 360 pixels wide
- **THEN** its picture shows the box 360 pixels wide

#### Scenario: A look that grows and one that does not

- **WHEN** a screen draws a box as high as the window that hides what overflows, with a list of 2,000 pixels in it, and the request names a look that is 768 pixels high with `"grows": 512` and one that is 768 pixels high without `grows`
- **THEN** the picture of the first look is 2,304 pixels high, and that of the second 768

#### Scenario: What the app is told of a look

- **WHEN** a screen writes the density of its pixels and its user agent, and the request names a look of 360 pixels with a touch screen and one of 1440 without
- **THEN** it writes the density 1 and the same user agent in both

#### Scenario: Where a screen stands

- **WHEN** the request says of one screen that it stands in the build after alone, and both builds answer its address
- **THEN** the build before is not asked for it, and it is told as new

#### Scenario: A screen in the build before alone

- **WHEN** the request says of one screen that it stands in the build before alone, and both builds answer its address
- **THEN** the build after is not asked for it, and it is told as gone

#### Scenario: An address with a query

- **WHEN** a screen of the request has the address `/list?page=2`
- **THEN** that address is loaded from the origin of each build

### Requirement: A request that cannot be used is refused

The command SHALL refuse a request that is no JSON, lacks a part, holds a part that it does not know, holds a value that cannot be used, names no look or no screen, names a scene that it does not hold, gives two looks or two scenes one name, names one address twice in one scene, or names a screen that stands in neither build. It SHALL name the part, write nothing and start no engine.

#### Scenario: Each fault of the shape

- **WHEN** the command is run with a request for each of these faults
- **THEN** each run ends with the status 1 and names the part, and no folder is written and no engine starts

#### Scenario: Each value that cannot be used

- **WHEN** the command is run with a request in which a width is 0, one in which a height is 20,000, one in which the step by which a look grows is 0, one in which it is 20,000, one in which an origin is `localhost`, one in which an origin has a path, and one in which an address does not begin with `/`
- **THEN** each run ends with the status 1 and names the part, and no folder is written and no engine starts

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

When the command ends, is stopped by a signal or is killed, no process that it started SHALL run on, and none that its engines started. A run SHALL end an engine without waiting for it to end by itself, and the processes of an engine that it gave up SHALL NOT run on beside the next. A run that drew its screens SHALL NOT fail for an engine that is slow to end.

#### Scenario: Each end

- **WHEN** the command ends by itself after a comparison and after a failure, is stopped with SIGINT, SIGTERM and SIGHUP, and is killed with SIGKILL while it takes pictures
- **THEN** none of the engines that ran before the end and none of the processes that they had started runs on, and the run that compared ends with 0

#### Scenario: An engine that does not end by itself

- **WHEN** a run ends an engine that goes on when its pipe is closed
- **THEN** the engine has ended in less than 2 seconds

#### Scenario: An engine that a run gave up

- **WHEN** a page gives no picture at its first load, and the run loads it again in another engine
- **THEN** none of the processes of the first engine runs while the second draws

### Requirement: What a killed run was writing is cleared by the next

A run SHALL write into a folder beside that of `--out`, whose name begins with that name and ends with `.unfinished`, and give it the name of `--out` at its end. A later run with the same `--out` SHALL clear at its start such a folder of a run that has ended, when no engine of that run runs then, and SHALL leave one into which another run still writes or whose engine still runs.

#### Scenario: A run after one that was killed

- **WHEN** the command is killed with SIGKILL while it takes pictures, and is run again with the same `--out` after the engines of the first run have ended
- **THEN** after the first run the folder of `--out` is not there and beside its place stands one folder whose name begins with the name of `--out` and ends with `.unfinished`, and after the second the folder of `--out` is there and none that ends with `.unfinished`

#### Scenario: A run while the engines of a killed one still run

- **WHEN** the command is killed with SIGKILL while it takes pictures and its engines are stopped with SIGSTOP, and is run again with the same `--out`
- **THEN** the second run ends with 0, and the folder of the first that ends with `.unfinished` is still there

#### Scenario: Two runs with one folder

- **WHEN** a second run with the same `--out` starts while the first takes pictures
- **THEN** the run that ends first writes the folder whole, and the other ends with the status 1, names the folder and leaves it as it is

### Requirement: A screen of a request can ask for its hovers

A screen of the request of `compare` MAY hold `hover`, which is `true` or `false`, and a screen without it is one with `false`. For a screen with `true` that stands in both builds, the command SHALL compare the screen under the pointer too, in each look without a touch screen. For a screen with `true` that stands in the build after alone, it SHALL draw the hovers of that build and compare them with nothing. A screen with `false` is compared at rest alone, and its pages are loaded as often as without this part.

#### Scenario: A screen that asks and two that do not

- **WHEN** a request names three screens whose link takes another color under the pointer in the build after alone, the first with `"hover": true`, the second with `"hover": false` and the third without `hover`
- **THEN** a change with the state `hover` is told for the first screen and none for the others, and the app is asked for the second and for the third as often as by a request without `hover`

#### Scenario: A look with a touch screen

- **WHEN** such a screen with `"hover": true` is compared in a look with a touch screen and in one without
- **THEN** the change is told in the look without a touch screen alone

#### Scenario: A screen in the build after alone

- **WHEN** a screen with `"hover": true` and a link that takes another color under the pointer stands in the build after alone
- **THEN** it is told as new, the link is held among the hovers, and no change with the state `hover` is told for it

#### Scenario: A value that is no truth value

- **WHEN** the command is run with a request in which `hover` of a screen is `"yes"`
- **THEN** the run ends with the status 1 and names the part, and no engine starts

### Requirement: The call hovers draws the hovers of one build

`screen-renderer hovers <request> --out <folder>` SHALL read a request that holds the origin of one running build as `app`, and the looks, the scenes and the screens as the request of `compare` holds them, a screen with its address and its scene alone. It SHALL draw each screen in each look without a touch screen, at rest and under the pointer, and write the folder with `materials.json`, `cuts/` and `pictures/`. A screen that cannot be drawn SHALL be named as `compare` names one that cannot be compared, and the run goes on. The folder, the status, the output and the processes of a run follow the requirements of `compare`.

#### Scenario: One build with a link

- **WHEN** `hovers` is run with a request that names one build, a scene with a cookie, a dark look 1440 wide without a touch screen, a look with one, and a screen whose link takes another color under the pointer
- **THEN** the run ends with the status 0, the app got the cookie, and the folder holds `materials.json` with one hover in the look without a touch screen and none in the other, a cut of it at rest and one under the pointer in `cuts/`, and the two whole pictures in `pictures/`, dark and 1440 wide

#### Scenario: A screen that answers with 500

- **WHEN** `hovers` is run with a screen that answers with the status 500 and one that answers with a link
- **THEN** the first is named as not compared with its reason, and the hover of the second is held

#### Scenario: A folder that exists

- **WHEN** `hovers` is run with `--out` that names a folder that exists
- **THEN** the run ends with the status 1, and the folder is as it was

#### Scenario: How a run of hovers ends

- **WHEN** a run of `hovers` ends with hovers, and another is run against an app that does not answer
- **THEN** the first prints the folder and the counts and ends with 0, the second ends with 1 and leaves no folder, and neither leaves a process

### Requirement: A request of hovers that cannot be used is refused

`hovers` SHALL refuse a request for each fault for which `compare` refuses one, a request that holds a part of the request of `compare` that its own does not hold, and one in which no look is without a touch screen. A refused request ends the run with the status 1 and the name of the part, and no engine starts.

#### Scenario: Each part of a request of compare

- **WHEN** `hovers` is run with a request that holds `before`, one that holds `after`, one whose screen holds `hover`, and one whose screen holds `before`
- **THEN** each run ends with the status 1 and names the part, and no engine starts

#### Scenario: Looks with a touch screen alone

- **WHEN** `hovers` is run with a request whose only look has a touch screen
- **THEN** the run ends with the status 1 and names the looks, and no engine starts

#### Scenario: Each fault that compare refuses

- **WHEN** `hovers` is run with a request for each fault of the shape and each value that `compare` refuses, without those of `before` and `after`
- **THEN** each run ends with the status 1 and names the part, and no engine starts

### Requirement: A run starts as many engines as the computer has room for

`compare` and `hovers` SHALL draw with one engine for each core that is idle when the run starts, where a part of a core counts as one and fewer than two count as two, but with no more engines than the cores that the run may use, and with no more than one for each whole GB, 1,000,000,000 bytes, of memory that no program uses then. What cannot be read SHALL count as none. A run SHALL start one engine where this gives none, and no more engines than the request has screens.

#### Scenario: An idle computer

- **WHEN** 9.4 of 10 cores are idle and 20 GB of memory are free
- **THEN** there is room for 10 engines

#### Scenario: A computer with a few idle cores

- **WHEN** 3.2 of 10 cores are idle and 20 GB of memory are free
- **THEN** there is room for 4 engines

#### Scenario: A computer without an idle core

- **WHEN** none of 10 cores is idle and 20 GB of memory are free
- **THEN** there is room for 2 engines

#### Scenario: A run that may use fewer cores than are idle

- **WHEN** 60 cores are idle, the run may use 2 of them, and 200 GB of memory are free
- **THEN** there is room for 2 engines

#### Scenario: A computer with one core

- **WHEN** the one core of the computer is not idle and 20 GB of memory are free
- **THEN** there is room for 1 engine

#### Scenario: A computer with little memory

- **WHEN** 9.4 of 10 cores are idle and 3.1 GB of memory are free
- **THEN** there is room for 3 engines

#### Scenario: A computer without the memory for one engine

- **WHEN** 9.4 of 10 cores are idle and 0.6 GB of memory are free
- **THEN** there is room for 1 engine

#### Scenario: A computer that cannot be read

- **WHEN** neither the memory nor the use of the cores can be read
- **THEN** there is room for 1 engine

#### Scenario: The engines of a run

- **WHEN** `compare` and `hovers` each draw four screens, and then one, on a computer that has room for 2 engines when the run starts
- **THEN** each starts two engines in all for the four, and one for the one

### Requirement: A run with room for fewer engines than cores says so

When a computer has room for fewer engines than the cores that a run may use, `compare` and `hovers` SHALL say on their standard error for how many it has room, how much memory is free and how many cores are idle. Otherwise they SHALL say nothing of it.

#### Scenario: Room that the cores limit

- **WHEN** 3.2 of 10 cores are idle and 20 GB of memory are free
- **THEN** the line names 4 engines, 10 cores, 3.2 idle cores and 20.0 GB

#### Scenario: Room that the memory limits

- **WHEN** 9.4 of 10 cores are idle and 3.1 GB of memory are free
- **THEN** the line names 3 engines, 10 cores, 9.4 idle cores and 3.1 GB

#### Scenario: Room for as many as the cores

- **WHEN** 9.4 of 10 cores are idle and 20 GB of memory are free
- **THEN** there is no line

#### Scenario: The line of a run

- **WHEN** `compare` and `hovers` are each run on as many screens as there are cores
- **THEN** the standard error of each names the number of the engines that it started when they were fewer than the cores, and holds no such line when they were as many
