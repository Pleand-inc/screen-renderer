# screen-renderer

`screen-renderer` takes the pictures of the screens of a web app before and after a change, finds what differs, and writes the materials from which an AI agent judges the change and tells a person about it. It also draws the screens of one build at rest and with the pointer over each kind of element that can be pressed, so that an agent can review how they answer the pointer. And it lends its engine to a program, such as the tests of a web app, that speaks to a page itself, keeps the screens that this program made, and compares those of two runs.

It is made for agents. It draws with the engine of Chrome and opens no window. It knows nothing of your app: the caller builds and starts both builds, and names the screens.

## Use

It runs on macOS, and on Linux with the [packages that the engine needs](https://github.com/GoogleChromeLabs/chrome-for-testing#how-to-install-the-system-level-dependencies-required-for-archived-linux64-binaries). A language needs a font of the system: where there is none, its letters are drawn as boxes that look alike, and a changed word looks unchanged. The tool needs `curl`.

A release holds the built program and needs no Rust. These commands put the program of the latest one into the current folder, and stop when the archive differs from its checksum. `system` is `darwin-arm64`, `darwin-amd64`, `linux-arm64` or `linux-amd64`. The programs for Linux need the C library of Ubuntu 24.04 or a newer one.

```sh
system=darwin-arm64
from=https://github.com/Pleand-inc/screen-renderer/releases/latest/download
curl -fLO "$from/screen-renderer-$system.tar.gz" &&
  curl -fLO "$from/SHA256SUMS" &&
  shasum --algorithm 256 --ignore-missing --check SHA256SUMS &&
  tar -xzf "screen-renderer-$system.tar.gz"
```

For one version, write `releases/download/v0.1.0` with its number in place of `releases/latest/download`.

With Rust 1.100.1 the program is built from the source:

```sh
cargo install --locked --git https://github.com/Pleand-inc/screen-renderer
```

With the program in a folder of the `PATH`, a comparison is one call:

```sh
screen-renderer compare request.json --out changes
```

The request names the two running builds, the looks, the cookies of each scene and the screens. `before` and `after` of a screen say in which build it stands, and `hover`, `true` or `false` and `false` when it is left out, whether it is compared under the pointer too.

```json
{
  "before": "http://127.0.0.1:4001",
  "after": "http://127.0.0.1:4002",
  "looks": [
    { "name": "wide", "width": 1440, "height": 768, "touch": false, "scheme": "light", "grows": 512 },
    { "name": "narrow", "width": 360, "height": 4000, "touch": true, "scheme": "light" }
  ],
  "scenes": [{ "name": "signed-in", "cookies": [{ "name": "session", "value": "example" }] }],
  "screens": [
    { "address": "/", "scene": "signed-in", "before": true, "after": true, "hover": true },
    { "address": "/orders/new", "scene": "signed-in", "before": false, "after": true }
  ]
}
```

A look without `grows` is drawn at its height, which must be that of the highest screen. A look with `grows`, a step in pixels, is drawn at the lowest height, among its height and that height with whole steps added, at which no text and no element without child elements that the page displays ends below the window, whether a box cuts it off or not. Both builds of a screen are drawn at the higher of the two heights that they need, and a later load of a screen opens at the height that the load before it found. A height is at most 16,384 pixels, and a screen that needs more is named as not compared.

The time of a page, that of its timers and its clock, stands still from before it loads, and passes only as the tool grants it, without waiting for the clock of the machine. A page is drawn after 5,000 ms of its time since its load, or since the change of its look or of its height, and after rounds: each round puts the animations at their end, waits one frame and grants 1,000 ms, and rounds are made until one changes no element, ten at most. While a request of the page is open, its time stands still. A page that does not rest is drawn 5 seconds of the clock after the load or the change.

The request of `hovers` names one running build as `app`, and the looks, the scenes and the screens as that of `compare` does, a screen with its address and its scene alone. At least one look has no touch screen, and the screens are drawn in those looks alone.

```json
{
  "app": "http://127.0.0.1:4001",
  "looks": [{ "name": "wide", "width": 1440, "height": 4000, "touch": false, "scheme": "light" }],
  "scenes": [{ "name": "signed-in", "cookies": [{ "name": "session", "value": "example" }] }],
  "screens": [{ "address": "/", "scene": "signed-in" }]
}
```

| Call | What it does |
| --- | --- |
| `screen-renderer compare <request> --out <folder>` | Compares, and writes the folder |
| `screen-renderer hovers <request> --out <folder>` | Draws each screen at rest and with the pointer over the first element of each kind, and writes the folder |
| `screen-renderer engine --reach <host>...` | Starts the engine, passes the messages of its protocol between the caller and the engine, and keeps the screens that the caller asks it to keep |
| `screen-renderer compare-kept <before> <after> --out <folder>` | Compares two folders of kept screens, without an engine and without a build, and writes the folder |
| `screen-renderer install` | Downloads the engine, about 106 MB, and prints where it is. The first call that needs the engine does it too |
| `screen-renderer --version` | Prints the version of the tool and of the engine |

An element can be pressed when it is a link, a button, a control of a form, a `summary` or a `label`, when its role is one of those, when it takes the focus by `tabindex`, or when it sets the pointer of a hand that the element around it does not set. Elements of one screen in one look with the same tag, the same styles and the same size at rest are one kind.

An element is hovered without the pointer of the engine. The element that the middle of its box shows and each of its ancestors are put into the state `:hover`, and that element gets the events of a mouse that comes, each ancestor too for `pointerenter` and `mouseenter`. A hover ends when the state is taken away and the events of a mouse that leaves are given. After each, the animations are put at their end, the page is granted 1,000 ms of its time, which a request that is open does not hold, and rounds are made; the tool waits for the requests that the page began since the hover, 5 seconds at most.

A page is told that the computer has a mouse, on each system and for each call, so that a style inside `@media (hover: hover)` is drawn on a server too. In a look with a touch screen it is told of the touch screen instead.

A screen with `"hover": true` that stands in both builds is hovered in each look without a touch screen: on the pages of the second load of that look, where its pictures differed at the first load, and on a load once more in each build where they did not. The elements of the two builds are paired as for the differences, and the first pair of each pair of kinds is hovered. Under each hover the tool reads the boxes, counted from the corner of the hovered element, the texts, the styles of the elements and of their `::before` and `::after`, and what a `canvas` shows, and holds that against the same reading at rest. A pair whose readings change the same in both builds is done without a picture. For a pair that changes otherwise, both builds are pictured while it is hovered; what the pointer changes is then the points that differ from the picture at rest, counted from the corner of the element, and a hover differs when that differs between the builds. Where one differs, both builds are loaded a third time, those pairs alone are hovered, and a difference that this load shows too is told as a change with the state `hover`. Of the elements of the build after without a pair, the first of each kind is drawn and held under `hovers`. A screen with `"hover": true` in the build after alone has its hovers drawn and held the same way.

The caller of `engine` runs it as a process and speaks the [DevTools protocol](https://chromedevtools.github.io/devtools-protocol/) over its pipes. Each line of the standard input goes to the engine as one message, and each message of the engine comes as one line of the standard output, which holds nothing else. What the tool itself says is on the standard error.

```sh
screen-renderer engine --reach 127.0.0.1 --reach my-app.localhost
```

```json
{"id":1,"method":"Target.createTarget","params":{"url":"http://127.0.0.1:4001/"}}
```

The caller gets an engine without a window, a sound or a port, with an empty profile of its own that is gone when the call ends by itself. A page is refused each permission that it asks for, and a file that it sends is not kept, until a message of the caller says otherwise. `--reach` is given once for each host, a name or an IP address of version 4 without a scheme or a port: the engine reaches every port of these hosts, and no other host. `*.` before a name, as in `--reach '*.localhost'`, stands for each name under that name and not for the name itself. A frame of another site and a frame that is sandboxed without its origin have a target of their own, of the type `iframe`; another port of a host is the same site. `--scale 2` gives each page two pixels for each CSS pixel, `--scale 3` three, and without it a page has one. The emoji of macOS follow that scale and not one that a message emulates. Several calls can run at once, each with an engine of its own.

The call ends with 0 when its standard input ends, without waiting for an answer: read each answer that you need before you close the input. It ends with 1 when the engine ends before the input does, when a message cannot be written because the caller closed the standard output, and when the engine cannot be installed. What a call left that was stopped by a signal or killed is cleared by a later one that starts when the engine of that call runs no more.

One message is for the tool itself. It keeps the page of a session as it stands, such as with a dialog that a test opened, under a name in a folder:

```json
{"id":7,"sessionId":"<session of the page>","method":"ScreenRenderer.keep","params":{"folder":"screens/after","name":"orders / dialog open / 360"}}
```

The tool takes the picture of the window and reads the elements, writes both and answers `{"id":7,"sessionId":"…","result":{"picture":"<SHA-256 of the file of the picture>"}}`. It does not wait for the page to rest and does not stop its animations: do so before, and set the size of the window that the picture is to have. The page has one pixel for each CSS pixel. A relative `folder` is one of the folder in which the call was started. A name is any text, a screen takes the place of an earlier one of its name, and no other screen is removed, so give each run an empty folder. Several calls can keep into one folder. A page that cannot be kept is answered with an `error`, one that gives no answer after a minute.

The tool asks the engine in the session of the caller, with ids from -1,000,000,001 downwards, and the caller does not hear those answers: use no such id. A caller that turned on the events of `Runtime` hears of one more world of the page, `screen-renderer`.

`compare-kept` matches the screens of two such folders by their names:

```sh
screen-renderer compare-kept screens/before screens/after --out changes
```

`compare` and `hovers` draw with several engines at once: one for each core that is idle when the run starts and for each GB of memory that is free then, whichever is less, and no more than the cores that the run may use. Two are started where the memory holds them, also when no core is idle. When there is room for fewer engines than cores, the run says so on the standard error.

A run of `compare`, `compare-kept` or `hovers` ends with 0 whether it found changes or hovers or none, with 1 when it could not compare or draw, and each call ends with 2 when it was called in a wrong way. `--no-sandbox` starts the engine without its sandbox, for a container or a system that gives none. The engine is kept in `~/Library/Caches/screen-renderer` on macOS and `~/.cache/screen-renderer` on Linux, or in the folder that `SCREEN_RENDERER_CACHE` names.

## The folder

| Path | What it holds |
| --- | --- |
| `materials.json` | What changed, as facts |
| `cuts/` | Each change before and after, cut out with what stands around it, and each hover at rest and under the pointer |
| `pictures/` | The whole screens that the changes and the hovers are shown on |

The parts of `materials.json`:

| Part | What it tells |
| --- | --- |
| `changes` | Each change once with its number, its state, `rest` or `hover`, its pages, its cuts, the words that changed with their places, and the differences that explain it. A change with the state `hover` holds the element under the pointer, with its tag, its text and its place on the screen that its pictures show, and its cuts and pictures show both builds under the pointer. Changes under the pointer in one look that change the same points, counted from the corner of the element, are one |
| `hovers` | The hovers of the build after that are compared with nothing, as `hovers` tells them |
| `notHovered` | The elements that were not hovered, as `hovers` tells them, with their pages as a change holds them and the build in which the reason holds: `before`, `after` or `both`. Elements of two builds are apart |
| `differences` | Each difference of the elements once with its count and its pages: a text, a style, a size, an element that is new or gone, what became wider than its place, a text that broke into lines of one or two characters |
| `words` | Each word that changed once, with its count, its pages and its changes |
| `new`, `gone` | The screens that stand in one build alone |
| `notCompared` | The screens that could not be compared, with the reason |
| `differsAtEachLoad` | The places that differ between two loads of one build, such as a number that the server writes anew |
| `endedElsewhere` | The screens that lead to another address |

Each place is one on the whole picture, in pixels.

`compare-kept` writes the same folder. There a scene is the name of a kept screen, its address the path and the query at which the page stood, and its look the width of its picture. `looks` holds the widths alone, the places of the words are empty, `engine` names each version that drew one of the screens, and `notCompared`, `differsAtEachLoad`, `endedElsewhere`, `hovers` and `notHovered` are empty.

The folder of `hovers` holds `materials.json`, and in `cuts/` and `pictures/` the cut and the whole screen of each hover at rest and under the pointer, named `hover-<number>-rest.png` and `hover-<number>-hover.png`. The parts of its `materials.json`:

| Part | What it tells |
| --- | --- |
| `app`, `looks`, `drawn` | The build, the looks, and the number of the screens that were drawn |
| `hovers` | Each hover once with its number, its look, its pages, the element with its tag, its text and its place, its cuts and whole pictures, the styles of the element that the pointer changes, and whether the pointer changes any point. Hovers of one kind that change the same points, counted from the corner of the element, are one with the count of their screens |
| `notHovered` | Each element that was not hovered once, with its tag, its text, its look, the reason, the count of its screens, its pages, and one of its screens with the place of the element on it. The reason is `covered` when another element shows at the middle of the element, `page changed` when an earlier hover left the page changed. Elements in one look with the same reason, tag, text, width and height are one, on one screen as on several |
| `notCompared` | The screens that could not be drawn, with the reason |

## What it does not do

- It finds no screens, gives no verdict, calls no AI and makes no page for a person.
- It does not press, type, scroll or give the focus. A caller of `engine` can do so with its own messages.
- `compare-kept` refuses a screen that changed and was kept by a version of the tool that reads other styles. A page that moves between its picture and the reading of its elements is kept with a reading that does not fit.
- `engine` gives no client of the protocol for any language, changes no message, does not hold the time of a page as `compare` does and is started without the setting that `compare` needs for it, does not start the app, and reaches no host that is given as an IP address of version 6. What a message changes in the engine after its start is the caller's.
- In `compare` it hovers the first pair of each pair of kinds alone, so a pair that answers the pointer in another way than the first of its kinds is missed. A screen in the build before alone has no hover.
- It hovers the first element of each kind alone, at the middle of the element. An element that looks as the first of its kind at rest and answers the pointer in another way is missed.
- When the page does not come back to what it was at rest after a hover ended, such as with a menu that stays open, the elements that are left on that page are not hovered.
- A look with a touch screen has no hover. What a script draws after a round without a change, without a request, is not drawn. A script that asks whether an event comes from the user is told that it does not.
- A page that draws on a `canvas` over frames, plays a video, or writes after a round without a change is drawn before it rests.
- In `compare` a hover that differs between the builds in no value that is read, such as a `mask`, is not told.
- One load gives the first pictures of all looks, so a part that a screen draws only when it is loaded in another look than the first is missed.
- It reads no element inside an svg, a frame or a shadow root, and no text that a style sheet writes. A change there is told with its pictures and without a value.
- A look stands for no phone: the user agent and the density of the pixels are the same in each.
- In `compare` and `hovers` the engine reaches the hosts of the builds and no other, so a font or a picture from another host is not drawn.

## Working on it

```sh
git submodule update --init
(cd code-checks && pnpm install --frozen-lockfile --ignore-scripts)
```

`code-checks` holds the checks of the code. `node code-checks/scripts/run-a-released-tool.ts spec-units` starts `spec-units`, the tool that keeps the specs, in the version that stands in `released-tools.json`, and downloads it once for a computer. The commands need Rust 1.100.1, Node 26.15.0 and pnpm 12.26.0. `oxlint`, `oxfmt` and `tsrs` are in `code-checks/node_modules/.bin`, which goes on the path:

```sh
export PATH="$PWD/code-checks/node_modules/.bin:$PATH"
```

The scripts that the engine runs, `src/page/*.ts`, are TypeScript. `build.rs` takes their types out, and the binary holds the result.

| Command | What it checks |
| --- | --- |
| `node code-checks/scripts/find-comments.ts` | no file holds a comment |
| `node code-checks/scripts/check-workflows.ts --runner ubuntu-24.04 --runner ubuntu-24.04-arm --runner macos-latest` | the workflows |
| `node code-checks/scripts/lint-rust.ts --manifest-path Cargo.toml` | the lint of the code |
| `cargo fmt --check` | the format of the code |
| `oxlint --deny-warnings` | the lint of the scripts |
| `oxfmt --check` | the format of the scripts |
| `tsrs -p tsconfig.json` | the types of the scripts |
| `cargo test` | the code, with the engine and small pages of the tests |
| `node code-checks/scripts/run-a-released-tool.ts spec-units check` | the specs and the open units |

A change of what the tool does is a unit: a proposal, a design and the changes of the specs in `units/open/<name>/`, made with `node code-checks/scripts/run-a-released-tool.ts spec-units start <name>` on the branch of the work. A pull request goes into `develop`. The merge of `develop` into `main` is a release: raise `version` in `Cargo.toml`, and in `Cargo.lock` with it, before it.

`SCREEN_RENDERER_WITHOUT_A_SANDBOX=1 cargo test` runs the tests on a system that gives the engine no sandbox. The tests need a font with Korean, such as `fonts-noto-cjk`.

## Licence

Licensed under either of the Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE)) or the MIT license ([LICENSE-MIT](LICENSE-MIT)), at your option.
