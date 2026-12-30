# Proposal

## Why

A suite of visual regression tests brings a page into many states: it signs in, answers a request with a failure, picks a file, opens a dialog. `compare` cannot reach those states, because it opens an address and does nothing else. Such a suite drives the page through `engine`, takes a picture of each state and compares it with the picture of an earlier run.

The pictures alone say where two runs differ and not why. A line that was added at the top of a page moves everything below it, so one box that holds the whole page is told, and a color and a text that changed further down stand in it unnamed. Tried on 2026-12-30 with one planted change of three things: a comparison of the pictures told one place of 720 by 1,334 pixels, and `compare` told the three differences with their values, because it reads the elements of both pages.

`compare` can do so because both builds run beside each other. A suite that compares with an earlier run has no earlier build any more. It has what it kept, and today that is a picture.

## What Changes

- **A message keeps a screen.** While `screen-renderer engine` runs, the message `ScreenRenderer.keep` keeps the page of its session as it stands: its picture and a reading of its elements, in a folder and under a name that the caller gives.
- **A call compares two folders of kept screens.** `screen-renderer compare-kept <before> <after> --out <folder>` matches the screens by their names and writes the same folder as `compare`: `materials.json` with each change, the differences of the elements that explain it, the words that changed, the screens that are new and gone, the cuts and the pictures. It starts no engine and needs neither build.

What this does not do:

- It brings no page into a state, waits for no rest and takes no picture twice. The caller does so, and says when the page stands as it wants it.
- It chooses no states and no combinations of them, and gives no verdict.
- It keeps no screen of an engine that was started with `--scale 2` or `3`, and none of a frame.
- It tells no place of a single word, as `compare` does. That place is read from the open page, and the pages are gone.
- It changes nothing of `compare` and `hovers`.

## Impact

- A new spec `kept-screens`. In the spec `lending`, the requirement "The messages pass as they are" names the message that is the tool's.
- `src/lending.rs` tells the message of the tool from those of the engine. New modules keep a screen, read a folder of kept screens and compare two of them. `src/materials/` takes what was compared from a request or from two folders. `src/main.rs` and `README.md` name the call and the message.
- The version becomes `0.2.0`. The merge into `develop` releases nothing.
- A test that keeps a screen in the place of taking a picture pays for the reading. Measured on 2026-12-31 on a Mac with pages of 215, 895 and 2,595 elements: 6, 21 and 58 ms beside 44, 45 and 59 ms for the picture, and 3, 12 and 33 KB on disk beside 64, 265 and 356 KB.
