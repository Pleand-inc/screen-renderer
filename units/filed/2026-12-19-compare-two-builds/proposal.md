# Proposal

## Why

An AI agent that changes a web app cannot see what its change did to the screens. It can take pictures, but two pictures do not say which element changed, by which value, or that a text no longer fits. A person who is told about the change later needs the same facts again, with pictures.

The tools that compare two builds were read before this proposal. Most compare pictures alone. renderdiff, which is also made for agents, names the element and the value behind a change, and tells no place of a changed word, no text that no longer fits and no screen that stands in one build alone. It needs Node and Playwright. None of the tools was run.

## What Changes

The repository gets the command `screen-renderer`, one program in Rust.

```text
screen-renderer compare request.json --out changes

request.json                          changes/
  two addresses of running apps         materials.json   what changed, as facts
  the screens to compare                cuts/            each change before and after
  the widths to take them in            pictures/        the whole screens
  the cookies of each scene
```

- It draws with the engine of Chrome, `chrome-headless-shell`, in one version that the program names. The first run downloads it, about 106 MB, and checks it. No window, no icon and no question for a permission appears.
- It compares each screen in each width, and loads a screen that looks changed once more before it tells a change. A part that differs at each load, such as a number that the server writes anew, is told apart from a change.
- `materials.json` holds facts, and no sentence that explains them:
  - each change with one number, the pages that show it, a cut before and after, and the whole pictures
  - each text before and after, with the place of each word that changed
  - each value before and after, with its element and its place
  - what became wider than its place, and which text broke into lines of one or two characters
  - the same value or word that changed in many places once, with the count and the pages
  - the screens that are new or gone
  - the screens that could not be compared, with the reason
- The app sees the same clock and the same random numbers in both builds. Neither the app nor the engine reaches a host but those of the two apps.

It knows nothing of one app: the screens, the widths and the cookies come with the request.

Measured on 2026-12-19 with a trial in TypeScript that is not the code of this unit, on one build of an app of 659 screens in three widths: 1,977 pictures with the values of the elements in 146 seconds, none failed, with at most 2.7 GB of memory. A comparison takes the pictures of two builds, and loads what changed again, so it takes longer. The command itself, measured on 2026-12-19 on the same app on a busy Mac: 285 seconds and at most 1.6 GB where nothing changed, 1,185 seconds and at most 3.4 GB where each screen changed.

What this does not do:

- It finds no screens by itself, and builds and starts no app.
- It gives no verdict, calls no AI, and makes no page for a person.
- It does not press, type, hover or scroll. A screen that is higher than the height in the request is named as not compared.
- What a screen draws only when it is loaded in another width than the first of the request is missed, since one load gives the pictures of all widths. What it draws by a timer after it came to rest is missed too.
- It reads no element inside an svg, a frame or a shadow root, and no text that a style sheet writes. A change there is told with its pictures and without a value.
- A look is a width, a height, a touch screen and a color scheme. It stands for no phone: the user agent and the density of the pixels are the same in each.
- It runs on macOS, and on Linux with the packages that the engine needs. Not on Windows: the standard library of Rust cannot hand the engine its pipe there.
- It is published in no registry. It is built from the repository.

## Capabilities

### New Capabilities

- `command`: the request, the folder that is written, and how a run ends.
- `engine`: the engine, its download, and what it shows and reaches.
- `pictures`: how a screen is taken, and when a part counts as changed.
- `materials`: what `materials.json` holds.

### Modified Capabilities

None.

## Impact

- A two-way door. Nothing uses the tool yet.
- Crates: `serde` and `serde_json` for JSON, `png` for pictures, `rawzip` and `miniz_oxide` to unpack the engine, `sha2` to check it. The download is made by `curl`, which macOS and most Linux systems have.
- The engine stays in the cache folder of the user. The tool downloads it and does not hand it on, since it is open under which licence a copy may be handed on.
- The pull requests of the repository also check the code: format, lint, build and tests, with the engine on the runner.
