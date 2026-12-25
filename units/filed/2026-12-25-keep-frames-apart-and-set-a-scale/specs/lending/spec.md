## ADDED Requirements

### Requirement: A frame of another site has a process of its own

The lent engine SHALL keep a frame out of the process of the document that holds it when the frame is of another site than that document, or is sandboxed without the origin of its address. A caller that attaches to the targets of that document SHALL get a target of the type `iframe` for each such frame, and none for another frame. Another port of a host is of the same site. A frame that is kept apart SHALL take each new size that the page gives it.

#### Scenario: The targets of the frames of a page

- **WHEN** a page holds two frames of another host that the call names, a frame that is sandboxed without its origin, one that is sandboxed with it, one of the origin of the page and one of another port of its host, and messages attach to the targets of the page
- **THEN** a target of the type `iframe` comes for the first three and none for the others, and each of the three tells the text of its document when a message asks it

#### Scenario: A frame in a frame

- **WHEN** a frame of another host holds a frame of the origin of the page, and messages attach to the targets of the page and then to those of the outer frame
- **THEN** the page has a target for the outer frame alone, and the outer frame has one for the inner

#### Scenario: A frame that gets another size

- **WHEN** a page holds a frame of another host and a sandboxed one, gives each the height that its text needs whenever the frame tells it, and messages give the window a wide and a narrow width in turn, five times each
- **THEN** after each change each frame tells the new width as its own, and the height that its text needs at that width

### Requirement: The call takes the scale of the pixels

A page of the lent engine SHALL have as many pixels for each CSS pixel as `--scale` names, in the width and in the height, and one when the call names no scale. The scale is 1, 2 or 3. The window of a page SHALL have the same size in CSS pixels at each scale, and the emoji of the system SHALL have the width that they have on a screen of that scale. The calls `compare` and `hovers` SHALL take no scale.

#### Scenario: What a page tells of its scale

- **WHEN** the call is run without `--scale`, and with `--scale 1`, `--scale 2` and `--scale 3`, and a page tells its `devicePixelRatio` and the size of its window
- **THEN** it tells 1, 1, 2 and 3, and one size in each run

#### Scenario: An emoji at a scale

- **WHEN** the call is run on macOS with `--scale 1` and with `--scale 2`, and a page tells the width of an emoji of Apple Color Emoji in letters of 14 pixels
- **THEN** the emoji is 18 CSS pixels wide at the scale 1, and 14 at the scale 2

#### Scenario: A scale for a comparison

- **WHEN** `compare` and `hovers` are given a request, a folder and `--scale 2`
- **THEN** each ends with 2 and prints how the command is called

#### Scenario: A picture at a scale

- **WHEN** the call is run with `--scale 2`, and a page tells the size of its window and a message asks for a picture of it
- **THEN** the picture is twice as wide and twice as high as the window

## MODIFIED Requirements

### Requirement: The call lends the engine of the version that the tool names

`screen-renderer engine --reach <host>...` SHALL start `chrome-headless-shell` in the version that the code names, with the settings that a comparison starts it with, but for four: the hosts, the scale, the processes of the frames, and the setting that a comparison needs because it holds the time of a page, which the lent engine SHALL NOT have. When the cache does not hold that version, the call SHALL say on its standard error that it downloads it, and install it before it starts it, as the spec `engine` says of `install`. An engine that cannot be installed SHALL end the call with the status 1 and with the reason on its standard error.

#### Scenario: The engine that a page tells

- **WHEN** the call is run and a message asks the engine for its version
- **THEN** the answer names `HeadlessChrome` with the version that `screen-renderer --version` prints for the engine

#### Scenario: A setting of a comparison

- **WHEN** a page that is higher than its window tells the width of its window and the width that its content has
- **THEN** the two are the same, as in a comparison, which hides the scrollbars

#### Scenario: The setting for a time that is held

- **WHEN** the engine is started with the same hosts and folder for `compare` or `hovers`, and for the call without a scale
- **THEN** it is given `--run-all-compositor-stages-before-draw` for the first alone, `--site-per-process` for the call alone, and each other flag in both

#### Scenario: A call without the engine

- **WHEN** the call is run with an empty cache, and with a cache that holds another version alone
- **THEN** in each run the standard error says that it downloads the version, the standard output holds no line of that, a message that follows is answered, and the other version is still in the cache

#### Scenario: An engine that does not arrive

- **WHEN** the call is run with an empty cache, and the host answers with an archive in which one byte differs
- **THEN** the call ends with 1, its standard error names the version and says that the SHA-256 is another one, its standard output is empty, and the cache holds no engine of that version

### Requirement: A wrong call of the lending is refused

A call without `--reach`, with a `--reach` without a host, with a host that is more than a name, an IP address of version 4 or `*.` before a name, with a `--scale` that names no scale, with more than one `--scale`, or with a word that it does not know SHALL end with the status 2, print how the command is called, and start no engine. Such a name or address holds letters and digits of ASCII, `.` and `-`, and begins with a letter or a digit. The part of a name after `*.` that follows its last dot, or the whole of it when it holds no dot, holds a letter.

#### Scenario: A wrong call

- **WHEN** the call is run without `--reach`, with `--reach` as its last word, with `--reach --no-sandbox`, with a flag that it does not know, and with a word after the hosts that is no flag
- **THEN** each run ends with 2 and prints how the command is called, and no engine was started

#### Scenario: A host that is more than a host

- **WHEN** the call is given as a host `127.0.0.1:4001`, `http://127.0.0.1`, `[::1]`, `a,b`, `a b`, `a_b`, `é.localhost`, `.a` and the empty text
- **THEN** each run ends with 2 and prints how the command is called, and no engine was started

#### Scenario: A `*` that stands elsewhere than before a name

- **WHEN** the call is given as a host `*`, `*.`, `*a`, `a.*`, `a.*.b`, `*.*.a`, `*..a`, `*.localhost:4001`, `*.a,b` and `*.a b`
- **THEN** each run ends with 2 and prints how the command is called, and no engine was started

#### Scenario: A `*.` before what ends in digits

- **WHEN** the call is given as a host `*.0.0.1`, `*.127.0.0.1`, `*.1` and `*.localhost.1`
- **THEN** each run ends with 2 and prints how the command is called, and no engine was started

#### Scenario: A scale that is none

- **WHEN** the call names a host and is given `--scale` as its last word, `--scale 0`, `--scale 4`, `--scale 1.5`, `--scale two`, `--scale -1`, and `--scale 2` twice
- **THEN** each run ends with 2 and prints how the command is called, and no engine was started

#### Scenario: A host of each kind

- **WHEN** the call is given `localhost`, `my-app.localhost`, `127.0.0.1` and `*.localhost`
- **THEN** each run starts the engine
