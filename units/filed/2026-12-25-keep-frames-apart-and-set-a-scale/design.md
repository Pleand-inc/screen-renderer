# Design

## Context

- `FLAGS` of `src/engine/pipe.rs` holds 16 flags with which the engine is started for `compare`, `hovers` and `engine` alike. `Start::flags` adds the profile, the hosts and `--no-sandbox`.
- `--run-all-compositor-stages-before-draw` came with the unit `a-shorter-compare`: without it, a page whose time was held while another page of the engine loaded gave no picture. `engine` holds no time.
- The levels of design that this change touches are the code and the architecture: what the start of the lent engine fixes, and what its caller may name.
- Tried on 2026-12-25 on macOS with chrome-headless-shell 159.0.8154.112, started with the flags of the tool by a program beside it. The suite with frames is that of a web app with 274 browser tests.

| Flags beside those of the tool | What ran | What came |
| --- | --- | --- |
| none | tests that read frames | no target of the type `iframe`, each test failed |
| `--site-per-process` | the same tests | passed |
| `--site-per-process` | a file of 31 tests on frames, four runs, two of them at a scale of 2 | 1, 6, 2 and 3 failed, a frame did not take its new height within 30 s |
| `--site-per-process`, without `--run-all-compositor-stages-before-draw` | the same file, three runs | 31 of 31 each time |
| `--site-per-process`, without `--run-all-compositor-stages-before-draw` | the whole suite | 272 of 274; the two call the browser with a window by its name |
| `--force-device-scale-factor=2` | the test that counts the emoji of a line | passed; an emulated `deviceScaleFactor` of 2 did not |

- A page written to show the frame that stops, with one to twelve frames, drawn at once or late, and one to four pages at once, gave no stop in twenty changes of the width with either set of flags. What brings the stop about in the suite was not found.

## Decisions

### Each lent engine keeps the frames apart

- The engine of the call is started with `--site-per-process`, without a word of the caller.
- Reason: a browser with a window gave the frames of the suite targets of their own, and a caller that attaches to targets cannot ask for them later, because the engine reads the flag at its start.
- Rejected: a flag of the call. Each caller that reads frames would have to know it, and a test that meets its first frame would fail for a reason that the engine does not tell.
- Rejected: `--site-per-process` for `compare` and `hovers`. They read no element inside a frame, and their pictures would have to be held against the ones of before.
- Cost: a process for each site that a page holds.

### The lent engine is started without the setting for held time

- `--run-all-compositor-stages-before-draw` is given for `compare` and `hovers` alone.
- Reason: it is there for a time that is held, and the frames of a suite stopped with it.
- Cost: a caller that holds the time of a page by a message while another page loads may get no picture, as `compare` did. One file of the suite holds the time of a page and passed.

### The caller names the scale

- `--scale` takes 1, 2 or 3 and becomes `--force-device-scale-factor` of the engine. Without it the flag is not given, and the engine draws with one pixel.
- Reason: the scale that a message emulates does not reach the font of the emoji, so the start is the only place for it. The callers differ: one suite holds pictures at one pixel, and another counts what a line holds at two.
- Rejected: a scale of 2 for each lent engine. It would change the pictures of the callers that hold some.
- Rejected: any number. A scale such as 1.5 was asked for by nobody and would need a rule for how it is written.

### What a start is for is one value

- `Start` holds what the engine is started for: a run that holds time, or a lending with its scale. The flags that differ follow from that value.
- Reason: a flag of frames or of the scale beside a run of `compare` cannot be written then.

### Another port of a host is the same site

- A frame of another port of the host of its page gets no target. The spec says so, and the README too.
- Reason: the engine keeps sites apart and not origins, and a port is no part of a site. A caller reads such a frame through the session of the page, as before.
- Rejected: `--isolate-origins`, which takes a list of origins. The callers make their ports while they run.

## Scenario review

Searched: 4 requirements. The run returned 20 clauses, 4 of them shown in part and none without a scenario, and 5 behaviors.

Ended: 2026-12-25T14:37:27Z

Cut:

- Nothing was cut. The delta adds two requirements with two scenarios each, and modifies two requirements of the spec `lending`, each of which keeps the scenarios of the main spec under their names and gets one more: "The setting for a time that is held" and "A scale that is none".

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| A frame of another site and a sandboxed one have a process, for two frames of one other site and for a frame in a frame | | "The targets of the frames of a page" holds two frames of the other host; "A frame in a frame". The requirement now promises the target and not a process for each frame, since two frames of one site may share one |
| A frame of the origin of the page gets none, for one that stands in a frame of another site | | "A frame in a frame": the sentence now measures a frame against the document that holds it |
| A frame takes a new size, for the height and for a frame of another site | | "A frame that gets another size" |
| The settings of a comparison but for four, for the other settings | | "The setting for a time that is held" holds every flag of the two starts against each other |
| A frame of another port of the host gets no target | "A lent engine gives a frame of another site a process of its own" of the proposal, by the meaning of a site | "The targets of the frames of a page" |
| The emoji keep their width at `--scale 2` | "a scale that a message emulates does not change that width" of the proposal | "An emoji at a scale" |
| The window gets fewer CSS pixels at a scale | "how many pixels each page has for a CSS pixel" of the proposal: the scale changes the pixels and not the window. Run, the window is 800 by 600 at each scale | "What a page tells of its scale" |
| `hovers` starts its engine as a lent one | "It changes no picture of `compare` and `hovers`" of the proposal | "The setting for a time that is held" names both calls |
| `compare` and `hovers` take `--scale` | "they take no `--scale`" of the proposal | "A scale for a comparison" |

Asked:

- None.

Dropped:

- None.

Not searched: the scenarios and the sentences that the table adds.

## How it is tested

- Each scenario has a test. The scenario "The setting for a time that is held" is a test of the flags that `Start` gives, because no small page shows what the setting does.
- The suite with the frames and the suite that already runs on the call run on the tool built from this change before it is merged.
