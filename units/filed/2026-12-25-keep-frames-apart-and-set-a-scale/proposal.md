# Proposal

## Why

Test suites that ran in a browser with a window were tried on `screen-renderer engine` on 2026-12-25. Two things that a window gives were missing from the lent engine, and one setting of it got in the way:

- **Frames.** A client reads a frame of another site through a target of the type `iframe`, which the engine makes when the frame has a process of its own. The lent engine keeps each frame in the process of the page, so no such target came, and every test that reads a frame failed.
- **The scale.** On a screen with two pixels for each CSS pixel, the emoji of macOS have another width than on one with one pixel. The engine draws with one, and a scale that a message emulates does not change that width: a test that counts the emoji of a line got 11, 11 and 8 where a window gives 12, 12 and 6.
- **A setting for `compare`.** With frames in processes of their own, a file of 31 tests on frames failed in 1 to 6 tests in each of four runs, other ones each time, because a frame did not take its new height. The engine was started with `--run-all-compositor-stages-before-draw`, which `compare` needs because it holds the time of a page. Without it, three runs passed 31 of 31.

With the three changes, tried with the same engine and flags beside the tool, the suite with the frames passed 272 of 274 tests. The two that failed call the browser with a window by its name.

## What Changes

- **A lent engine gives a frame of another site a process of its own**, and so a target of its own.
- **`screen-renderer engine` takes `--scale 1`, `2` or `3`**: how many pixels each page has for a CSS pixel. Without it the scale is 1, as today.
- **A lent engine is started without the setting that `compare` needs to hold the time of a page.**

What this does not do:

- It changes no picture of `compare` and `hovers`: their engine is started as before, and they take no `--scale`.
- It takes no scale between whole numbers, such as 1.5, which no caller asked for.

## Impact

- The spec `lending`: the requirements "The call lends the engine of the version that the tool names" and "A wrong call of the lending is refused", and two new ones.
- `src/engine/pipe.rs`, `src/lending.rs`, `src/main.rs` and `README.md`.
- A caller whose page holds frames of other sites gets a process for each of them, which takes more memory.
