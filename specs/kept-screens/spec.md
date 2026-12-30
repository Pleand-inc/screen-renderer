# kept-screens

## Purpose

A test that brought a page into a state can have the tool keep that screen, with its picture and what its elements are, and a later run can be compared with an earlier one without the earlier build: the tool tells what changed between two folders of kept screens and which elements explain it.

## Requirements

### Requirement: A message keeps the page as it stands

While the call `engine` runs, a line of its input with the method `ScreenRenderer.keep`, the `sessionId` of a page and the parameters `folder` and `name` SHALL keep that page in the folder under the name: the picture of its window and a reading of its elements, as the page stands, without a wait for its rest. A folder that is not there SHALL be made. The answer SHALL be one line with the `id` and the `sessionId` of the message and a `result` that holds as `picture` the SHA-256 of the file of the picture, and SHALL be written after both are in the folder.

#### Scenario: A state that the caller made

- **WHEN** a caller presses a button that opens a dialog, scrolls the page, and keeps it under a name in a folder that is not there
- **THEN** the answer has the id and the session of the message, the folder holds at that moment a screen of that name with a picture that shows what a picture of the window shows that the caller takes itself, the answer holds the SHA-256 of that file, and a comparison with the page before the press tells the text of the dialog as new under that name

#### Scenario: The same page kept twice

- **WHEN** a page that does not change is kept under two names
- **THEN** both answers hold the same SHA-256

### Requirement: A name stands for one screen of a folder

A name SHALL be any text that is not empty. A screen that is kept under a name that the folder holds already SHALL take the place of the earlier one, two names that differ in a letter or a sign SHALL be two screens, and the screens of other names SHALL stay, those of an earlier run included.

#### Scenario: A name that is kept again

- **WHEN** a folder holds two screens, and one of them changes a word and is kept again under its name
- **THEN** the folder holds two screens, the one with the later word and the other as it was

#### Scenario: Names of each kind

- **WHEN** screens are kept under `목록 / 360`, `목록 - 360`, `../목록`, `List`, `list`, a name of 300 letters and one with a line break
- **THEN** the folder holds seven screens with those names, and nothing is written beside the folder

### Requirement: Keeping a screen leaves the page and the session as they are

The tool SHALL change nothing of the page that it keeps, such as its document, the values of its scripts, its focus, its selection, its scrolling, its animations or the size of its window, and SHALL turn no group of events of the session on or off.

#### Scenario: A page before and after

- **WHEN** a page with a focused field, a selected text, a scrolled box, an animation that goes on and a script that counts each change of the document is kept
- **THEN** its document, the names of the values of its window, its focus, its selection, its scrolling, the state of its animation, the size of its window and the count are what they were

#### Scenario: The events of a caller

- **WHEN** a caller turned on the events of `Runtime` and not those of `Network`, keeps the page, and the page then writes to its console and asks for a file
- **THEN** the caller hears of the console, and of nothing of the network

### Requirement: The caller goes on while a screen is kept

Messages that come after one that keeps a screen SHALL be given to the engine without waiting for it, and several screens SHALL be kept at once. The answers of the engine to what the tool asks it for a kept screen SHALL not be written to the caller. An event that the engine sends because of it is an event of the engine and SHALL be written as each other one.

#### Scenario: Messages behind one that keeps

- **WHEN** a line that keeps a page is followed at once by twenty that ask for the version of the engine
- **THEN** each of the twenty-one ids is answered once, and no answer has another id

#### Scenario: A page that answers nothing

- **WHEN** one page has an open dialog of `alert` and is kept, another page is kept after it, and then a line closes the dialog
- **THEN** the second page is kept while the first waits, and the first after its dialog was closed

#### Scenario: An event that a kept screen causes

- **WHEN** a caller that turned on the events of `Runtime` keeps a page
- **THEN** it hears of a new world with the name `screen-renderer`

### Requirement: A screen that cannot be kept is answered with an error

A message that cannot be carried out SHALL be answered with one line that has its `id`, its `sessionId` when it gave one, and an `error` with a `code` and a `message` that names the cause. It SHALL make no screen, leave an earlier screen of its name as it was, and not end the call. This holds for a message whose parameters are missing, empty or unknown, one without a session, a session that the engine does not know, a session of a frame, a page with another number of pixels for a CSS pixel than one, a folder that cannot be written, and a page that gives no answer within one minute.

#### Scenario: Parameters that are wrong

- **WHEN** lines keep a page without a `name`, with an empty one, without a `folder`, with an empty one, with a parameter `scale`, and without a `sessionId`
- **THEN** each is answered with its id, its session when it gave one, and an error with a code and the cause, the folder holds no screen, and the next right line is kept

#### Scenario: A page that cannot be read

- **WHEN** lines keep a session that does not exist, a frame of another site by its session, a page of a call with `--scale 2`, and a page whose pixels a message of the caller doubled, the last under a name that the folder holds
- **THEN** each is answered with an error that names the cause, and the folder holds the earlier screen alone, as it was

#### Scenario: A folder that cannot be written

- **WHEN** a line names as its folder a path that is a file
- **THEN** it is answered with an error that names the path, and the file is as it was

#### Scenario: A page that gives no answer in time

- **WHEN** a page has an open dialog of `alert` for more than one minute
- **THEN** the line that keeps it is answered after one minute with an error that says that no answer came in time, the folder holds no screen, and the next message is answered

### Requirement: Several calls keep into one folder

Calls of `engine` that run at once SHALL be able to keep screens of other names in the same folder, and the folder SHALL then hold the screens of each.

#### Scenario: Two calls at once

- **WHEN** two calls keep five screens each, under other names, in one folder at the same time
- **THEN** the folder holds ten screens

### Requirement: The call compare-kept compares two folders of kept screens

`screen-renderer compare-kept <before> <after> --out <folder>` SHALL match the screens of the two folders by their names and write a folder as `compare` does: a screen of both that differs as a change with its cuts and its pictures, one of the folder after alone as new, and one of the folder before alone as gone. Folders without a name in common SHALL be compared too. The call SHALL start no engine, reach no host and leave both folders as they are. It SHALL end and print as the spec `command` says of a comparison, where a screen of both folders counts as compared.

#### Scenario: Each kind of screen

- **WHEN** the folder before holds the screens `same`, `changed` and `gone`, the folder after `same`, `changed` and `new`, and the cache of the user holds no engine
- **THEN** the call ends with 0, prints 2 compared, 1 change, 1 new, 1 gone and 0 not compared with the path of `materials.json`, the file tells each under its name with its pictures and the change with its cuts, both folders are as they were, the cache holds no engine, and the app of the pages was asked for nothing

#### Scenario: Nothing changed

- **WHEN** both folders hold the same screens
- **THEN** the file tells no change, and the folder holds no picture

#### Scenario: No name in common

- **WHEN** the folder before holds the screen `one` alone and the folder after `other` alone
- **THEN** the call ends with 0 and prints 0 compared, 1 new and 1 gone

#### Scenario: Other files in a folder

- **WHEN** a folder of kept screens also holds a file of the caller, a folder, and what a killed call left of a screen that it was keeping
- **THEN** the call compares the screens that were kept, and tells of no other

### Requirement: A change of a kept screen holds what explains it

The tool SHALL find the parts that changed between two pictures of a name, join them, gather the same change of several screens and tell the differences of the elements as it does for a comparison of two builds.

#### Scenario: A line that moves what stands below it

- **WHEN** a kept screen gets a new line at its top, and below it a text takes another color and a button another word
- **THEN** the change holds a new element with the text of the line, the style `color` with both values, and the text of the button with both words, and `words` holds the word that changed

#### Scenario: A difference that is not seen

- **WHEN** a line one pixel high takes a color 8 steps lighter
- **THEN** no change is told

#### Scenario: One change on two screens

- **WHEN** two screens of the same width change the same word in the same way
- **THEN** one change is told, with both names

#### Scenario: A new screen whose text does not fit

- **WHEN** the folder after alone holds a screen with a text that is wider than its place
- **THEN** the screen is told as new, and the overflow as a difference

### Requirement: The materials say which kept screens they tell of

In the `materials.json` of `compare-kept`, the scene of a screen SHALL be its name, its address the path and the query at which the page stood, in the folder after when it stands in both, and its look the width of its picture, of the later picture when the two differ. `looks` SHALL hold the name and the width of each look and nothing of a height, a touch screen or a scheme, which the caller chose for each page. `before` and `after` SHALL be the two folders as the call names them, and `engine` each version of the engine that drew one of the screens. The places of the words of a text SHALL be empty.

#### Scenario: What stands in the file

- **WHEN** the page `/list?tab=2` with the title `목록` is kept as `목록 / 360` in a window of 360 pixels and as `목록 / 1440` in one of 1,440, before and after a word changed
- **THEN** each change names its page with the path `/list`, the address `/list?tab=2` and the title in both, its scene and its look `360` or `1440`, `looks` holds the two with their widths alone, `before` and `after` are the folders of the call, `engine` is the version that the tool names, and the changed text has no place of a word

#### Scenario: Another address and another width

- **WHEN** one name was kept at `/old` in a window of 360 pixels before and at `/new` in one of 400 after
- **THEN** one change is told, with the address `/new` and the look `400`

#### Scenario: Screens of two versions of the engine

- **WHEN** the screens of the folder before were drawn by another version of the engine than those of the folder after
- **THEN** both are compared, and `engine` holds both versions

### Requirement: A folder that cannot be compared is refused

The call SHALL end with 1, name what it cannot use and write no folder when `<before>` or `<after>` is not there or holds no kept screen, when what the tool notes of a kept screen cannot be read, when a picture or a reading that it needs is missing, cannot be read or is not the one that was kept, when a reading that it needs holds other styles than the tool reads, and when `<folder>` cannot be used for `compare`. It needs the pictures and the readings of the screens that changed, both of those that are new, and the pictures of those that are gone. A call without two folders or `--out`, or with a word that it does not know, SHALL end with 2 and print how the command is called.

#### Scenario: A folder without screens

- **WHEN** `<before>` is not there, in a second run `<after>` is not there, and in two more runs one of them holds only a file of the caller
- **THEN** each run ends with 1, names that folder and leaves nothing at `<folder>`

#### Scenario: A kept screen that is not whole

- **WHEN** in runs of their own the picture of a screen that changed is missing, its reading is missing, its reading is cut off, its picture is that of another screen, the picture of a screen that is new and of one that is gone is missing, and what the tool notes of a screen is no JSON
- **THEN** each run ends with 1, names the file, and leaves nothing at `<folder>`

#### Scenario: A screen that is the same and has no picture any more

- **WHEN** the picture of a screen that is the same in both folders is missing
- **THEN** the call ends with 0 and tells no change

#### Scenario: A reading with other styles

- **WHEN** a screen that changed was kept with a list of styles that lacks one of the tool, and in a second run with one more
- **THEN** each run ends with 1, says that the screen was kept by a version of the tool that reads other styles, and leaves nothing at `<folder>`

#### Scenario: A folder for the result that is taken

- **WHEN** `--out` names a folder that holds a file, and in a second run a file
- **THEN** each run ends with 1, and what was there is as it was

#### Scenario: A wrong call

- **WHEN** the call names one folder, three folders, no `--out`, and the word `--no-sandbox`
- **THEN** each run ends with 2 and prints how the command is called
