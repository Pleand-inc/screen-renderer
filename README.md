# screen-renderer

`screen-renderer` takes the pictures of the screens of a web app before and after a change, finds what differs, and writes the materials from which an AI agent judges the change and tells a person about it.

It is made for agents. It draws with the engine of Chrome and opens no window.

The tool is being built, and nothing can be run yet.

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
| `spec-units/target/release/spec-units check` | the specs and the open units |

A change of what the tool does is a unit: a proposal, a design and the changes of the specs in `units/open/<name>/`, made with `spec-units start <name>` on the branch of the work. A pull request goes into `develop`.

## Licence

Licensed under either of the Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE)) or the MIT license ([LICENSE-MIT](LICENSE-MIT)), at your option.
