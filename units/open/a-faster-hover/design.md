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

### A picture with the bytes of the picture at rest is not read

- The bytes of the picture after the pointer left are compared with those of the picture at rest first. Equal bytes mean a page that came back, and the picture is read into points only when they differ.
- Reason: each of 631 such pictures had the bytes of the picture at rest. No two pictures were seen with the same points and other bytes; if the engine gave such a pair, the points are read as now, so the result is the same.

### The picture under the pointer is read apart from the lane

- The lane hands the picture under the pointer to another thread and goes on with the next element. It waits for the points of a look when the look ends, and in `compare` before the pairs are compared.
- Reason: the next hover needs only whether the page came back to rest.

### The points are compared without copies

- `what_differs_in` and `squares_that_differ` read the two pictures in place.
- Reason: 64 ms a hover went to 3 ms, and 141 ms a pair to 16 ms.

### The lanes stay at 4

- Reason: with 8 lanes the files were the same in the runs made, and the waits of 100 ms can end at another moment under more load. No run showed that they do not.

## Risks

- The measures are of 46 screens that one app draws by example. The screens of an app, and more screens, were not measured. The time of the caller's run that took 6,886 s with the hover is measured when this is built.
- The pictures stay 16,384 points high where a part of the page is as high as the window. That height and the two waits are what a hover still costs.

## How it is tested

- The scenario of the delta: a test that runs a request twice and holds the two folders against each other.
- The scenarios that the specs hold stay as they are and pass.
- The measures: the requests of the facts of this work, with the times and the hashes of the files against the tool before this change.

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
