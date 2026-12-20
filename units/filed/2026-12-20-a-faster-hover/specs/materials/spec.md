## ADDED Requirements

### Requirement: The same builds give a hover the same number and the same files

The hovers of `materials.json` SHALL have the numbers from 1 on without a gap, in the order of the screens in the request, then of the looks, then of the page. The name of each cut and of each whole picture of a hover SHALL hold its number. Two runs of one request on builds that answer the same SHALL write the same `materials.json`, apart from the time at which the run began, and the same bytes into each file of the folder, in whatever order and on however many threads the pictures of the run are read and written. The bytes of a cut and of a whole picture SHALL depend on its points alone.

#### Scenario: Hovers on three screens

- **WHEN** `hovers` draws three screens in one look, of which the first holds a button and after it a link that answer the pointer, the second the link of the first and after it a link of another kind, and the third a `summary` that answers the pointer
- **THEN** the hover of the button has the number 1, that of the link of the first screen 2, that of the other link 3 and that of the `summary` 4, and the names of the cuts and of the whole pictures of each hold its number

#### Scenario: Hovers in two looks

- **WHEN** `hovers` draws two screens in two looks without a touch screen, and each screen holds one link of a kind of its own that answers the pointer
- **THEN** the hovers of the first screen have the numbers 1 and 2 in the order of the looks, and those of the second 3 and 4

#### Scenario: Two runs of a request with many hovers

- **WHEN** `hovers` is run twice on a request of twelve screens that hold forty kinds of elements between them
- **THEN** the two folders hold files of the same names with the same bytes, and their `materials.json` differ in the time of the run alone

#### Scenario: Two runs of a comparison under the pointer

- **WHEN** `compare` is run twice with `"hover": true` on twelve screens of which four differ under the pointer and two hold an element that the build after adds
- **THEN** the two folders hold files of the same names with the same bytes, and their `materials.json` differ in the time of the run alone

#### Scenario: The pictures written on one thread and on eight

- **WHEN** the materials of one run of twelve screens with forty hovers are written once on one thread and once on eight
- **THEN** the two folders hold files of the same names with the same bytes and the same `materials.json`

#### Scenario: Pages of colored boxes whose files are kept

- **WHEN** `hovers` and `compare` draw the pages of colored boxes without text that are kept with the tests
- **THEN** each cut and each whole picture has the hash that is kept with the tests, which is that of the file that the tool wrote before its writer worked in a batch
