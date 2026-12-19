## ADDED Requirements

### Requirement: A change says in which state of the screen it shows

Each change of `materials.json` SHALL hold its state, `rest` or `hover`. A change with the state `hover` SHALL hold the element under the pointer, with its tag, its text and its place on the screen that the pictures show, and its cuts and its pictures SHALL show that screen under the pointer in both builds. A change at rest and a change under the pointer are never one change. Changes under the pointer are one change when their look is the same and their points, counted from the upper left corner of the element, are the same.

#### Scenario: A change at rest

- **WHEN** a word changes between the builds
- **THEN** the change holds the state `rest` and no element under the pointer

#### Scenario: A change under the pointer

- **WHEN** a link with the text `More` takes blue under the pointer in the build before and red in the build after
- **THEN** the change holds the state `hover`, the tag `a`, the text `More` and the place of the link, its cut before and its whole picture before show the link in blue, and its cut after and its whole picture after show it in red

#### Scenario: The same points at rest and under the pointer

- **WHEN** one screen changes the color of a box at rest, and another screen changes the same points under the pointer alone
- **THEN** two changes are told

#### Scenario: One link at two places

- **WHEN** two screens hold the same link, on the second 100 pixels lower, and it differs under the pointer between the builds on both in the same way
- **THEN** one change is told with 2 screens, and its element holds the place of the link on the screen that the pictures show

### Requirement: The materials hold the hovers that are compared with nothing

`materials.json` SHALL hold the part `hovers`: for `compare`, the hovers of the build after that are compared with nothing, and for `hovers`, each kind of element that the pointer was moved over. A hover holds its number, its look, its screens and its pages as a change holds them, the element with its tag, its text and its place, the paths of a cut at rest and a cut under the pointer and of the two whole pictures, the values of the element that differ between the two states, and whether the pointer changes any point. Hovers are one hover when their look, the kind of their element and the points that the pointer changes, counted from the upper left corner of the element, are the same.

#### Scenario: A link that changes its color

- **WHEN** `hovers` draws the screen `/list` in the look `wide` with a link `More` whose color is black at rest and blue under the pointer
- **THEN** the hover holds the number 1, the look `wide`, 1 screen and the page `/list`, the tag `a`, the text `More` and the place of the link, the paths of the two cuts and of the two whole pictures, each of which leads to a file, the color with both values, and that the pointer changes points

#### Scenario: A button that does not answer

- **WHEN** `hovers` draws a screen with a button that looks the same under the pointer
- **THEN** the hover holds the button and says that the pointer changes no point

#### Scenario: A layer that a style sheet draws

- **WHEN** `hovers` draws a link over which a `::before` draws a layer under the pointer, and no value of the link itself differs
- **THEN** the hover holds no value and says that the pointer changes points

#### Scenario: One kind on two screens

- **WHEN** `hovers` draws two screens that hold the same link, which takes blue under the pointer on both, and a third on which it takes red
- **THEN** two hovers are told, one with 2 screens and one with 1

#### Scenario: A button that the build after adds

- **WHEN** `compare` is run with `"hover": true` on a screen to which the build after adds a button that takes another color under the pointer
- **THEN** `hovers` holds the button with its two cuts, and holds no element that has a pair

### Requirement: The materials name the elements that were not hovered

The part `notHovered` of `materials.json` SHALL hold each element that was named as not hovered, with its tag, its text, its place, its screen, its look, the reason, and for `compare` the build.

#### Scenario: An element that was not hovered

- **WHEN** `hovers` draws a screen on which a layer covers the middle of a link
- **THEN** `notHovered` holds the link with its tag, its text, its place, its screen, its look and the reason `covered`, and no build

#### Scenario: An element covered in one build

- **WHEN** `compare` is run with `"hover": true` on a screen whose link is covered in the build before alone
- **THEN** `notHovered` holds the link with the build `before`
