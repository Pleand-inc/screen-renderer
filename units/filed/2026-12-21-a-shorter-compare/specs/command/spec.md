## MODIFIED Requirements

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
