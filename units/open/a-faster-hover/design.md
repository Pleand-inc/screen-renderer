# Design

## Context

- `under_the_pointer` of `src/hover.rs` moves the pointer over an element, waits for the page to rest, takes a picture of the whole page, reads the styles, moves the pointer off, waits again and takes a second whole picture. It reads both pictures into points, compares the second with the picture at rest to tell whether the page came back, and the first to tell what the pointer changes.
- `place` of `src/materials/files.rs` reads the two whole pictures of each hover again and encodes them for its cuts, one hover after another.
- `what_differs_in` and `squares_that_differ` of `src/points.rs` copy the pictures that they compare.
- The lanes of `src/run.rs` each drive one page of the engine. The writer runs after them on one thread.
- The level of design that this change touches is the code.

## Decisions

### Nothing is told otherwise

- Each way of this change leaves `materials.json`, apart from the time of the run, and each file of pictures and cuts as the tool writes them now.
- Reason: a hover that is told otherwise is a change that is missed or one that is not there. The ways below were held against the tool now by the text of `materials.json` and the hash of each file, on `hovers` and on `compare`.
- Rejected, each for telling otherwise: the picture of the surroundings of an element (42 of 1,225 hovers, and a layer cut where its edge points equal the page at rest), a forced state of `:hover` (42 of 155), pictures as high as the content (2 hovers and 2 changes fewer), a shorter wait (what answers the pointer after the wait).

### The writer reads a picture once and writes in a batch

- The writer keeps each picture that it read, and writes the cuts and pictures of a run on as many threads as the machine has cores.
- Reason: 48.8 s of 75.6 s of `hovers` and 38.5 s of 174.3 s of `compare` went to reading and encoding the same pictures again. In the copy the writer took 5.3 s and 5.6 s.
- The numbers of the hovers and of the changes, and the names of the files, are set before the batch, from the order of the request. Reason: a batch on threads ends in another order at each run.
- The work is split by the picture at rest of the hovers, and by the two pictures of the changes, and each thread takes every n-th of them in the order of their names. Reason: a thread then reads no picture that another thread writes, and no thread waits for a value that another holds; the rules of the code refuse a lock and a counter that threads share.

### A picture with the bytes of the picture at rest is not read

- The bytes of the picture after the pointer left are compared with those of the picture at rest first. Equal bytes mean a page that came back, and the picture is read into points only when they differ.
- Reason: each of 631 such pictures had the bytes of the picture at rest. No two pictures were seen with the same points and other bytes; if the engine gave such a pair, the points are read as now, so the result is the same.

### The picture under the pointer is read apart from the lane

- The lane hands the picture under the pointer to another thread and goes on with the next element. It waits for the points of a look when the look ends, and in `compare` before the pairs are compared. The third load of `compare` reads its pictures the same way.
- Reason: the next hover needs only whether the page came back to rest.
- A thread that reads or writes pictures and stops ends the run with a failure that says so. Reason: only a fault of the tool stops such a thread, and the next screen would meet it again.

### The points are compared without copies

- `what_differs_in` and `squares_that_differ` read the two pictures in place. `what_differs_in` passes over a row whose points are the same in both pictures.
- Reason: 64 ms a hover went to 3 ms, and 141 ms a pair to 16 ms.
- The picture at rest is still copied into each pair of `compare`. Reason: sharing it needs a value with two owners, which the rules of the code refuse, and it saved 0.3 s of 174 s in the copy.

### The lanes stay at 4

- Reason: with 8 lanes the files were the same in the runs made, and the waits of 100 ms can end at another moment under more load. No run showed that they do not.

## Risks

- The measures are of 46 screens that one app draws by example. The screens of an app, and more screens, were not measured. The time of the caller's run that took 6,886 s with the hover is measured when this is built.
- The pictures stay 16,384 points high where a part of the page is as high as the window. That height and the two waits are what a hover still costs.

## How it is tested

- The scenario of the delta: a test that runs a request twice and holds the two folders against each other.
- The scenarios that the specs hold stay as they are and pass.
- The mutants of the lines that this change touches, with all the tests but the one that reads the commit from git: 41 caught, 50 that do not build, 1 missed. The missed one is `||` to `&&` where a further load is asked for (`src/hover/compared.rs`), which the design of the unit `2026-12-20-the-hover-of-a-screen` keeps for its reason.
- The measures: the requests of the facts of this work, run twice with the tool built from this change and twice with the tool built from `develop`, on one machine of 10 cores. In each run `materials.json`, apart from the time of the run, and each file of pictures and cuts were the same as those of `develop`.

| Request | `develop` | This change |
| --- | --- | --- |
| `hovers`, 46 screens, 139 hovers | 75.9 s, 75.4 s | 30.0 s, 29.3 s |
| `compare` with the hover, 46 screens | 176.9 s, 176.9 s | 108.6 s, 109.1 s |
| `compare` without the hover | 26.6 s, 26.7 s | 23.0 s, 22.7 s |

## Scenario review

1 requirement with 3 scenarios was searched; the run returned 8 clauses, 4 of them not shown or shown in part, and 1 behavior.

Ended: 2026-12-20T07:38:39Z

Cut:

- none

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| "the numbers from 1 on", shown without a hover that is one with an earlier one before a later number | | Scenario "Hovers on three screens": the link of the second screen is the hover of the first, and the numbers go on without a gap; the sentence now says "without a gap" |
| "then of the looks" | | Scenario "Hovers in two looks" |
| "then of the page" | | Scenario "Hovers on three screens": the button stands before the link |
| "in whatever order the pictures of the run are read and written" | | Scenario "The pictures written on one thread and on eight" |
| The writer encodes the files with other settings than the tool before this change, the same at each run | "The bytes of a cut and of a whole picture SHALL depend on its points alone", and the proposal: the tool "writes the same files" | Scenario "Pages of colored boxes whose files are kept" |

Asked:

- none

Dropped:

- none

Not searched: the scenarios "Hovers in two looks", "The pictures written on one thread and on eight" and "Pages of colored boxes whose files are kept", the reworded scenario "Hovers on three screens", and the two sentences added to the requirement.
