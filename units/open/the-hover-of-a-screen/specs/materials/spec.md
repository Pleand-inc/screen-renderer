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

The part `notHovered` of `materials.json` SHALL hold each element that was named as not hovered, with its tag, its text, its look, the reason, for `compare` the build, its screens and its pages as a change holds them, and one of its screens with the place of the element on it. Elements that were not hovered are one when their look, their reason, their build, their tag, their text and the width and the height of their box are the same, on one screen as on several, and a screen that holds several of them is counted once.

#### Scenario: An element that was not hovered

- **WHEN** `hovers` draws the screen `/list` on which a layer covers the middle of a link
- **THEN** `notHovered` holds the link with its tag, its text, its look, the reason `covered`, 1 screen, the page `/list`, the screen `/list` with the place of the link on it, and no build

#### Scenario: One covered link on two screens

- **WHEN** `hovers` draws two screens that hold the same covered link, on the second 100 pixels lower
- **THEN** `notHovered` holds one element with 2 screens, each of its two pages holds its path, one whole address, its title, its scenes and 1 screen, and its place is that of the link on the screen that it names

#### Scenario: Two covered links of one screen that differ in their color alone

- **WHEN** `hovers` draws one screen that holds two covered links with the same text and the same size, one black and one red
- **THEN** `notHovered` holds one element with 1 screen and the place of one of the two links

#### Scenario: Covered elements with another tag or another height

- **WHEN** `hovers` draws a screen with a covered link, a covered button with the same text and the same size, and a covered link with the same text that is twice as high
- **THEN** `notHovered` holds three elements

#### Scenario: One link covered in another build on a second screen

- **WHEN** `compare` is run with `"hover": true` on two screens that hold the same link, covered in the build before alone on the first and in the build after alone on the second
- **THEN** `notHovered` holds two elements, one with the build `before` and one with the build `after`, and each of their pages holds the titles of the page before and after

#### Scenario: Two covered links with another text

- **WHEN** `hovers` draws two screens that each hold a covered link of the same size, with the text `More` on the first and `Less` on the second
- **THEN** `notHovered` holds two elements, each with 1 screen

#### Scenario: One link in two looks, for two reasons and with two sizes

- **WHEN** `hovers` draws in two looks a screen with a covered link, a second screen on which a link with the same text is left on a page that a hover changed, and a third on which a covered link with the same text is twice as wide
- **THEN** `notHovered` holds six elements: in each of the two looks the covered link of the first screen, the link with the reason `page changed` and the wider link

#### Scenario: An element covered in one build

- **WHEN** `compare` is run with `"hover": true` on a screen whose link is covered in the build before alone
- **THEN** `notHovered` holds the link with the build `before`
