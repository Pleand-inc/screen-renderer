# Proposal

## Why

On 2026-12-29 the browser tests of a web app ran on `screen-renderer engine` on a Linux runner for the first time. 101 of 2,415 failed, and all passed on macOS. Nearly all of the failures were of one kind: a style of the media query `(hover: hover)` was not drawn while the mouse of the page was over its element.

The engine reads from the system whether the computer has a mouse. A runner has none, so a page is told `(hover: none)` and `(pointer: none)`. On macOS the same engine tells `(hover: hover)` and `(pointer: fine)` whether a mouse is connected or not. The pictures of `compare` and `hovers` depend on it too: on Linux a hover that a style sheet writes inside `(hover: hover)`, as many do, is not drawn, and nothing tells the caller.

## What Changes

- **A page is told that the computer has a mouse, on each system.** This holds for `compare`, `hovers` and `engine`.
- A look with a touch screen is told of the touch screen, as before.

What this does not do:

- It changes no picture on macOS, where a page is told this already.
- It gives the call no word for a computer without a mouse, which no caller asked for.

## Impact

- The spec `engine`: one new requirement.
- `src/engine/pipe.rs` and `README.md`.
- On Linux a comparison finds hovers that it missed, so a run may tell changes that an earlier run of the same builds did not.
