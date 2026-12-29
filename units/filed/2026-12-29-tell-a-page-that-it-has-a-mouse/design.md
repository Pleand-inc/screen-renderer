# Design

## Context

- `FLAGS` of `src/engine/pipe.rs` holds the flags with which the engine is started for `compare`, `hovers` and `engine` alike.
- `dress` of `src/page/mod.rs` sends `Emulation.setTouchEmulationEnabled` for each look, with `true` for a look with a touch screen.
- The level of design that this change touches is the code: one more flag of the start.
- Read on 2026-12-29 with chrome-headless-shell 159.0.8154.112 in a container of `ubuntu:24.04` on arm64, from a page that writes its media queries:

| Flags | `(hover: hover)` | `(any-hover: hover)` | `(pointer: fine)` | `(any-pointer: fine)` | `(pointer: none)` |
| --- | --- | --- | --- | --- | --- |
| none | false | false | false | false | true |
| `--blink-settings` with the types of a mouse | true | true | true | true | false |

- On a runner `ubuntu-24.04` without the flag, a page of the lent engine and a screen of `compare` told none of the four, and every other test passed. On macOS the two tests passed without the flag.

## Decisions

### The flag names the types of a mouse at the start

- The engine is started with `--blink-settings=primaryHoverType=2,availableHoverTypes=2,primaryPointerType=4,availablePointerTypes=4`. In the engine 2 is a pointer that can hover, and 4 a fine pointer.
- Reason: every page of the engine gets it, and each frame that has a process of its own, without a message of the tool or of the caller.
- Rejected: `hover` and `pointer` as features of `Emulation.setEmulatedMedia`. By reports of other projects the engine leaves the two out; this was not tried here.
- Rejected: a word of the call. Each caller on Linux would have to know it, and a caller that does not know it gets screens without hovers and no failure that says so.
- Rejected: the flag on Linux alone. The page is then told what the system of a Mac says, which nothing here holds.
- Cost: the settings are names of the engine and no part of its protocol. A later version may drop them, and the tests of the media queries fail then on Linux.

### The available types are those of the mouse alone

- `(any-pointer: coarse)` is false without a touch screen.
- Reason: this is what a page is told on a Mac, and a style for a touch screen would be drawn beside that of a mouse otherwise.

### A touch screen is told in the place of the mouse

- A look with a touch screen, and a page for which a message turns the emulation of touch on, is told of the touch screen alone.
- Reason: the emulation of the engine replaces the types of the start, on macOS and on Linux, so nothing is built for it.

## Scenario review

Searched: 1 requirement with 3 scenarios. The run returned 7 clauses, 5 of them not shown or shown in part, and 2 behaviors.

Ended: 2026-12-29T01:26:16Z

Cut:

- none

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| A page in a look with a touch screen is told of the touch screen; a look without one is told of none | | "A look with a mouse and one with a touch screen" asks for the coarse pointer too |
| Whatever the system is and whatever is connected | | Three scenarios name macOS and a Linux without a mouse. The tests run on both: on a Mac, and on the runner of the check |
| `hovers` | | "A style for a mouse alone" |
| A page is told of the mouse although a message of the caller turned a touch screen on | The second sentence of the requirement | "A touch screen that a message turns on" |
| A frame of another site is told of no mouse | The first sentence: "and each frame of it" | "A page of the lent engine and its frame" |

Asked:

- none

Dropped:

- none

Not searched: the scenarios and the words that this review added
