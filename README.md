# screen-renderer

`screen-renderer` takes the pictures of the screens of a web app before and after a change, finds what differs, and writes the materials from which an AI agent judges the change and tells a person about it.

It is made for agents. It draws with the engine of Chrome and opens no window. It knows nothing of your app: the caller builds and starts both builds, and names the screens.

## Use

It runs on macOS, and on Linux with the [packages that the engine needs](https://github.com/GoogleChromeLabs/chrome-for-testing#how-to-install-the-system-level-dependencies-required-for-archived-linux64-binaries). A language needs a font of the system: where there is none, its letters are drawn as boxes that look alike, and a changed word looks unchanged. The tool needs `curl`, and Rust 1.100.1 to build.

```sh
cargo install --locked --git https://github.com/Pleand-inc/screen-renderer
screen-renderer compare request.json --out changes
```

The request names the two running builds, the looks, the cookies of each scene and the screens. `before` and `after` of a screen say in which build it stands.

```json
{
  "before": "http://127.0.0.1:4001",
  "after": "http://127.0.0.1:4002",
  "looks": [
    { "name": "wide", "width": 1440, "height": 4000, "touch": false, "scheme": "light" },
    { "name": "narrow", "width": 360, "height": 4000, "touch": true, "scheme": "light" }
  ],
  "scenes": [{ "name": "signed-in", "cookies": [{ "name": "session", "value": "example" }] }],
  "screens": [
    { "address": "/", "scene": "signed-in", "before": true, "after": true },
    { "address": "/orders/new", "scene": "signed-in", "before": false, "after": true }
  ]
}
```

A look must be as high as the highest screen, at most 16,384 pixels. A higher screen is named as not compared.

| Call | What it does |
| --- | --- |
| `screen-renderer compare <request> --out <folder>` | Compares, and writes the folder |
| `screen-renderer install` | Downloads the engine, about 106 MB, and prints where it is. The first comparison does it too |
| `screen-renderer --version` | Prints the version of the tool and of the engine |

A comparison ends with 0 whether it found changes or none, with 1 when it could not compare, and with 2 when it was called in a wrong way. `--no-sandbox` starts the engine without its sandbox, for a container or a system that gives none. The engine is kept in `~/Library/Caches/screen-renderer` on macOS and `~/.cache/screen-renderer` on Linux, or in the folder that `SCREEN_RENDERER_CACHE` names.

## The folder

| Path | What it holds |
| --- | --- |
| `materials.json` | What changed, as facts |
| `cuts/` | Each change before and after, cut out with what stands around it |
| `pictures/` | The whole screens that the changes are shown on |

The parts of `materials.json`:

| Part | What it tells |
| --- | --- |
| `changes` | Each change once with its number, its pages, its cuts, the words that changed with their places, and the differences that explain it |
| `differences` | Each difference of the elements once with its count and its pages: a text, a style, a size, an element that is new or gone, what became wider than its place, a text that broke into lines of one or two characters |
| `words` | Each word that changed once, with its count, its pages and its changes |
| `new`, `gone` | The screens that stand in one build alone |
| `notCompared` | The screens that could not be compared, with the reason |
| `differsAtEachLoad` | The places that differ between two loads of one build, such as a number that the server writes anew |
| `endedElsewhere` | The screens that lead to another address |

Each place is one on the whole picture, in pixels.

## What it does not do

- It finds no screens, gives no verdict, calls no AI and makes no page for a person.
- It does not press, type, hover or scroll.
- One load gives the first pictures of all looks, so a part that a screen draws only when it is loaded in another look than the first is missed.
- It reads no element inside an svg, a frame or a shadow root, and no text that a style sheet writes. A change there is told with its pictures and without a value.
- A look stands for no phone: the user agent and the density of the pixels are the same in each.
- The engine reaches the hosts of the two builds and no other, so a font or a picture from another host is not drawn.

## Working on it

```sh
git submodule update --init
(cd code-checks && pnpm install --frozen-lockfile --ignore-scripts)
(cd spec-units && cargo build --release --locked)
```

`code-checks` holds the checks of the code and `spec-units` the tool that keeps the specs. The commands need Rust 1.100.1, Node 26.15.0 and pnpm 12.26.0.

| Command | What it checks |
| --- | --- |
| `node code-checks/scripts/find-comments.ts` | no file holds a comment |
| `node code-checks/scripts/check-workflows.ts --runner ubuntu-24.04` | the workflows |
| `node code-checks/scripts/lint-rust.ts --manifest-path Cargo.toml` | the lint of the code |
| `cargo fmt --check` | the format of the code |
| `cargo test` | the code, with the engine and small pages of the tests |
| `spec-units/target/release/spec-units check` | the specs and the open units |

A change of what the tool does is a unit: a proposal, a design and the changes of the specs in `units/open/<name>/`, made with `spec-units start <name>` on the branch of the work. A pull request goes into `develop`.

`SCREEN_RENDERER_WITHOUT_A_SANDBOX=1 cargo test` runs the tests on a system that gives the engine no sandbox. The tests need a font with Korean, such as `fonts-noto-cjk`.

## Licence

Licensed under either of the Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE)) or the MIT license ([LICENSE-MIT](LICENSE-MIT)), at your option.
