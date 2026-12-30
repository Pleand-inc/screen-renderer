# Design

## Context

- `src/elements.rs` compares two lists of elements that are data alone: `differences_between` takes no page and no engine. What `compare` needs an open page for is the picture, the list of the elements and the place of each changed word.
- `src/lending.rs` passes lines without reading them. One thread reads the input, one writes what the engine says, and the main one tells the engine.
- The levels of design that this change touches are the code and the architecture: who owns the form of a kept screen, and what a call may ask of the page of its caller.
- Measured on 2026-12-31 on a Mac with chrome-headless-shell 159.0.8154.112, a debug build of the tool and pages of a table, seven times each, the middle one told:

| Elements | Picture | Reading | File of the picture | Reading as JSON | The same, deflated |
| --- | --- | --- | --- | --- | --- |
| 215 | 44 ms | 6 ms | 64 KB | 101 KB | 3 KB |
| 895 | 45 ms | 21 ms | 265 KB | 426 KB | 12 KB |
| 2,595 | 59 ms | 58 ms | 356 KB | 1,242 KB | 33 KB |

- In the same run the engine answered messages with negative ids, and `Page.createIsolatedWorld` gave a world to a page that a caller had opened.

## Decisions

### The caller asks for a screen in the call that it already has open

- `ScreenRenderer.keep` is a line of the input of `engine`, beside the messages of the protocol.
- Reason: the state that a test made is in the page of that engine and nowhere else. A message of the same form needs no second channel, and a client that passes messages by method and session can send it unchanged.
- Rejected: steps in the request of `compare`, such as a press and an upload. The tests of a caller already make their states, some with a server that fails on demand, and a list of steps would have to grow into a second language for tests.
- Rejected: a call that reads a page over a port. The lent engine opens none, by the spec `lending`.
- Rejected: the script that reads the elements as a file for the caller to run. Each caller would then hold the form of a reading, and a new version of the tool could not tell an old one.

### The tool asks in the session of the caller, with ids below zero

- Each kept screen has a thread that asks one question after the other, each with the same negative id, counted down from -1,000,000,000 for each screen. Before it asks, it tells the writer which id of which session it waits for, through the channel that carries what the engine says. The writer hands the answer on to it and writes every other message.
- Reason: a client counts its ids up from 0 or 1, so none is met. The channel keeps the order: the writer knows of the id before the engine can answer it. No value is shared between threads.
- Rejected: a session of the tool's own. The engine tells the caller of each session that is attached to a target, which a caller would then hear of.
- Rejected: one thread for all screens. A page with an open dialog answers nothing, and would hold up the others.
- Cost: a caller that has turned on `Runtime` hears of one more world, named `screen-renderer`, in the page that is kept. The README says so.

### What is kept is what stands there

- The tool takes the picture of the window, without a clip, and reads the elements in one call of a script in a world of its own. It ends no animation, hides no caret and does not wait.
- Reason: the caller goes on with the page after it, and what it hides or ends is part of its test. A caller that takes pictures today does these things already.
- Rejected: to make the page still as `compare` does. That puts a style sheet into the page and ends its animations.
- Cost: a page that moves between the picture and the reading has a reading that does not fit its picture. The caller sees it as a picture that differs each time.

### A page with more than one pixel for a CSS pixel is refused

- Reason: the places of the elements are counted in CSS pixels and the changed parts in pixels of the picture. No caller asked for another scale: the suite that this is made for draws at one.
- Rejected: to multiply the places. Fractions of a scale that a message emulates would need a rule for rounding.

### Three files for a screen

- A screen is `<SHA-256 of its name>.screen.json` with its name, address, title, versions and the SHA-256 of the other two files, `.screen.png` with the picture, and `.screen.elements` with the reading, deflated.
- The engine is asked for everything before a file is touched. The three files are then written under other names, the note of an earlier screen is removed, and the three are renamed, the note last. A keep that fails leaves the earlier screen, and one that is killed leaves files without a note, which are no screen.
- A comparison holds each file that it reads against its SHA-256 in the note. Two calls that keep one name at the same time can leave the picture of one beside the note of the other, and the comparison then refuses that screen instead of telling a wrong cause.
- Reason: the name of a screen is any text and need not fit a file. Files of one screen are touched by no other, so calls at once need no lock. A comparison reads the notes of all screens, and the picture and the reading of those alone whose SHA-256 differ.
- Rejected: one file for a folder. Calls that run at once would have to take turns.
- Rejected: the reading as plain JSON. It is 34 times as large, and larger than the picture.

### A reading holds the names of its styles

- The names of the styles stand in the file of the reading, and a comparison refuses a reading whose names are not those of the tool.
- Reason: the values of the styles of an element stand in the order of the list of the tool. After a version that adds one, an old reading would tell each value under the name of another. The names tell it without a number that someone has to raise.
- A screen whose picture did not change is not read, so it is not refused.

### Two folders are compared as two builds are

- `src/materials/` takes the looks, the screens and the two sides from a value that a request or two folders give. The parts, their joining, the differences, the words, the cuts and the form of `materials.json` are the code of `compare`.
- The step from two pictures and two readings to the parts with their differences is one function that `compare` and `compare-kept` call.
- Reason: a reader of the materials reads one form, and a rule on what counts as a change is held in one place.
- `looks` leaves out the height, the touch screen and the scheme for kept screens: the caller sets them for each page, and one entry could not hold them.
- Rejected: a look for each size of a window. The same change of two screens of one width would be told twice, because one of them is higher.
- Left out: `not compared`, which is empty. A page that shows one color in both folders was kept so by its caller.
- Left out: the places of the words. They would have to be read for each word of each screen, for a comparison that needs those of a few.

### A folder is the caller's to empty

- A keep removes no screen of another name, and a comparison takes each screen of a folder.
- Reason: the tool sees single messages and does not know where a run begins. Several calls may keep into one folder.
- Cost: a caller that keeps into the folder of an earlier run finds a state that is gone still there.

### Folders without a common name are compared

- Reason: `compare` ends well for a request whose screens all stand in one build alone. The counts say 0 compared.

### An empty folder is refused

- Reason: a path that is written wrongly would otherwise tell each screen as new or gone. A caller whose first run has no earlier one knows so, and does not call.

## Scenario review

Searched: 11 requirements. The run returned 58 clauses, 27 of them without a scenario or shown in part, and 8 behaviors.

Ended: 2026-12-30T21:43:24Z

Cut:

- The first notes held one requirement on the comparison. It was split into "The call compare-kept compares two folders of kept screens", "A change of a kept screen holds what explains it", "The materials say which kept screens they tell of" and "A folder that cannot be compared is refused", since each states another behavior.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The name, the reading and the files at the moment of the answer | | "A state that the caller made" |
| "Both as the page stands at that moment" | | The sentence now says that the page is kept as it stands, without a wait for its rest |
| Any text as a name, two names that differ | | "Names of each kind" |
| Nothing of the page is changed, for a selection and an animation | | "A page before and after" |
| A message is given to the engine without waiting | | "A page that answers nothing", whose dialog a later line closes |
| The id, the session and the code of an error, the parameters one by one, the pixels that a message sets, no screen, the call that goes on, the minute | | The four scenarios of "A screen that cannot be kept is answered with an error" |
| The cuts, and no host | | "Each kind of screen" |
| The address of the later folder and the width of the later picture | | "Another address and another width" |
| Each folder, each file of each kind of screen, a list of styles with one more, a file at `--out`, and no folder | | The scenarios of "A folder that cannot be compared is refused", and "A screen that is the same and has no picture any more" for what is not needed |
| No byte of a message is changed, the line of the tool is not given to the engine, its answers are not written | | "Messages to the tool and to the engine" |

Settled here, because each is a detail of the tool that a later unit can turn around, and nothing written spoke of it:

- Screens of an earlier run in a folder stay: "A folder is the caller's to empty". Shown by "A name that is kept again".
- The groups of events of the session stay on or off: the tool turns none on for its questions. Shown by "The events of a caller".
- An event that the tool causes is written: a caller that turned on `Runtime` asked for each world. Shown by "An event that a kept screen causes".
- A keep that fails leaves the earlier screen: "Three files for a screen". Shown by "A page that cannot be read".
- Two calls with one name at the same time: the comparison refuses a mixed screen, by the same section. Shown by the picture of another screen in "A kept screen that is not whole".
- No name in common is a comparison: "Folders without a common name are compared". Shown by "No name in common".
- A window of another width is told as a change with the later width. Shown by "Another address and another width".
- What a killed call left is no screen. Shown by "Other files in a folder".

Asked:

- None.

Dropped:

- None.

Not searched: the scenarios and the sentences that this review added.

## How it is tested

- Each scenario has a test. Those of keeping and comparing run the program with pages of the tests. The scenario of the limit waits for the one minute, beside the other tests.
- The suite that this is made for keeps its screens with a build of this change before the change is released: its time and the size of its folder are held against those of the pictures alone.
