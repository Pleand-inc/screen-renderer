## ADDED Requirements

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
