# checks-of-the-scripts

## Purpose

States in which language the scripts are written that the tool gives to the engine and that its tests give to macOS, what the build makes of them, and which checks read them.

## Requirements

### Requirement: The scripts are TypeScript and the repository holds no JavaScript

Outside `code-checks/` and `spec-units/`, git tracks no file whose name ends in `.js`, `.mjs`, `.cjs` or `.jsx`, and no `package.json`. The scripts are `src/page/reader.ts`, `src/page/same_for_both_builds.ts` and `tests/screens/what-appears.ts`.

#### Scenario: The files that git tracks

- **WHEN** the files that git tracks outside `code-checks/` and `spec-units/` are listed
- **THEN** none ends in `.js`, `.mjs`, `.cjs` or `.jsx`, none is a `package.json`, and `src/page/reader.ts`, `src/page/same_for_both_builds.ts` and `tests/screens/what-appears.ts` are among them

### Requirement: The build takes the types out of a script

The build script turns the text of a TypeScript script into JavaScript that holds no type: an annotation, a type parameter, a type argument, an `interface`, a `type`, a `declare`, an `as`, a `satisfies` and the `!` after a value are taken out, and each other statement stays. It does so in its own process and starts no program but `git`.

#### Scenario: An annotation and a type parameter

- **WHEN** the text `const first = <Item>(items: readonly Item[]): Item | undefined => items[0];` is turned into JavaScript
- **THEN** the result is `const first = (items) => items[0];` and a line end

#### Scenario: A declaration that leaves no statement

- **WHEN** a text of an `interface`, a `type`, a `declare const` and the statement `run();` is turned into JavaScript
- **THEN** the result is `run();` and a line end

#### Scenario: A type inside a value

- **WHEN** a text of `const seen = new Map<string, number>();`, `const sizes = { a: 1 } as const satisfies Record<string, number>;` and `const last = [sizes].at(-1)!;` is turned into JavaScript
- **THEN** the result is `const seen = new Map();`, `const sizes = { a: 1 };` and `const last = [sizes].at(-1);`, each with a line end

#### Scenario: The programs that the build starts

- **WHEN** `build.rs` and the modules under `build/` are read
- **THEN** the one program that they start is `git`

### Requirement: A script that cannot run is refused by the build

A text that cannot be read as TypeScript, or that breaks a rule of the language which an engine checks before it runs a script, is turned into nothing: it is refused with the name of its file, and the build ends with a status other than 0.

#### Scenario: A text that is no TypeScript

- **WHEN** the text `const = ;` of the file `reader.ts` is turned into JavaScript
- **THEN** it is refused, and the refusal names `reader.ts`

#### Scenario: A name that is declared twice

- **WHEN** the text `const a = 1; const a = 2;` of the file `reader.ts` is turned into JavaScript
- **THEN** it is refused, and the refusal names `reader.ts`

#### Scenario: A build with such a script

- **WHEN** `src/page/reader.ts` of a copy of the repository holds `const = ;` and `cargo build` is run in the copy
- **THEN** it ends with a status other than 0 and names `reader.ts`

### Requirement: The engine and macOS get the JavaScript that the build wrote

For each of the three scripts the build writes a file of the same name that ends in `.js` into the folder that cargo gives the build script for its output, and no file beside the source. The binary holds the text of `reader.js` and of `same_for_both_builds.js` of that folder, and the test of what appears on macOS gives `what-appears.js` of that folder to `osascript`.

#### Scenario: The folder of the build

- **WHEN** the repository was built
- **THEN** the folder that cargo gives the build script holds `reader.js`, `same_for_both_builds.js` and `what-appears.js`, and neither `src/page` nor `tests/screens` holds a file that ends in `.js`

#### Scenario: The text in the binary

- **WHEN** the bytes of the built binary are read
- **THEN** they hold the text of `reader.js` and that of `same_for_both_builds.js` of the folder of the build

#### Scenario: The script that reads a page

- **WHEN** a screen of two builds that differ in one text is compared
- **THEN** the materials hold the difference of that text, which the built `reader.js` read

#### Scenario: The script that gives both builds the same clock

- **WHEN** a page writes the time of its clock and a number of chance, and the screen is compared between two builds of that page
- **THEN** no change is told, which the built `same_for_both_builds.js` brought about

#### Scenario: The script of the test on macOS

- **WHEN** the test of what appears while pictures are taken runs on macOS
- **THEN** `osascript` runs the built `what-appears.js` and ends with 0

### Requirement: A changed script reaches the next build

The build script names each of the three scripts to cargo as a file whose change runs it again.

#### Scenario: The files that cargo watches

- **WHEN** what the build script told cargo in the last build is read
- **THEN** it holds `cargo:rerun-if-changed=` with each of `src/page/reader.ts`, `src/page/same_for_both_builds.ts` and `tests/screens/what-appears.ts`

### Requirement: The lint of the scripts takes the settings of `code-checks` and turns two of its rules on

`.oxlintrc.json` at the root extends `./code-checks/oxlintrc.json` and ignores `code-checks`, `spec-units` and `target`. Its `rules` turn `code-checks/no-bare-number` and `code-checks/no-schema-of-a-bare-number` on, each as one that fails the lint, and name no other rule. It holds no `plugins`, `jsPlugins` or `categories`. Outside `code-checks/` and `spec-units/`, git tracks no other settings file of Oxlint, and no script holds a line that turns a rule off. `oxlint --deny-warnings`, run at the root with `code-checks/node_modules/.bin` on the path, reads each TypeScript file outside the ignored folders, and ends with a status other than 0 when it reports a finding or a warning.

#### Scenario: The settings of the lint

- **WHEN** `.oxlintrc.json` is read
- **THEN** its `extends` is `["./code-checks/oxlintrc.json"]`, its `ignorePatterns` are `code-checks`, `spec-units` and `target`, its `rules` hold `code-checks/no-bare-number` and `code-checks/no-schema-of-a-bare-number` as `error` and no other, and it has no key `plugins`, `jsPlugins` or `categories`

#### Scenario: Another settings file or a line that turns a rule off

- **WHEN** the files that git tracks outside `code-checks/` and `spec-units/` are read
- **THEN** `.oxlintrc.json` at the root is the one settings file of Oxlint, and no TypeScript file holds `oxlint-disable` or `eslint-disable`

#### Scenario: A file of an ignored folder

- **WHEN** a TypeScript file under `target` holds a line comment and the lint is run
- **THEN** it does not name the file

#### Scenario: A fault that a rule of the plugin `code-checks` reports

- **WHEN** a TypeScript file under `src/page` holds a line comment and the lint is run
- **THEN** it reports the line under `code-checks(no-comments)` and ends with a status other than 0

#### Scenario: A fault that a rule which reads types reports

- **WHEN** a TypeScript file under `tests/screens` reads a property of a value of the type `any` and the lint is run
- **THEN** it reports the line under `no-unsafe-member-access` and ends with a status other than 0

#### Scenario: A file outside the folders of the scripts

- **WHEN** a TypeScript file at the root or under `src` holds a line comment and the lint is run
- **THEN** it reports the line under `code-checks(no-comments)` and ends with a status other than 0

#### Scenario: A warning

- **WHEN** the lint is run with settings that extend those of the root and set one rule to `warn`, on a file that breaks that rule alone
- **THEN** it ends with a status other than 0

#### Scenario: The files of the branch

- **WHEN** the lint is run on the files of the branch
- **THEN** it ends with 0

### Requirement: The format of the scripts is that of `code-checks`

`.oxfmtrc.json` at the root holds each option of `code-checks/oxfmtrc.json` with its value and no other option. Its `ignorePatterns` are those of that file with `code-checks`, `spec-units` and `target`, and its `$schema` may name another path. `oxfmt --check`, run at the root with `code-checks/node_modules/.bin` on the path, ends with a status other than 0 when a file that it reads has another format.

#### Scenario: The settings of the format

- **WHEN** `.oxfmtrc.json` and `code-checks/oxfmtrc.json` are read without `$schema` and `ignorePatterns`
- **THEN** both hold the same options with the same values

#### Scenario: The folders that the format leaves out

- **WHEN** the `ignorePatterns` of both files are read
- **THEN** those of the first are those of the second with `code-checks`, `spec-units` and `target`

#### Scenario: A script with another format

- **WHEN** a TypeScript file under `src/page` holds a statement with two spaces before its `=` and the check of the format is run
- **THEN** it names the file and ends with a status other than 0

#### Scenario: The files of the branch

- **WHEN** the check of the format is run on the files of the branch
- **THEN** it ends with 0

### Requirement: The types of the scripts are checked

`tsconfig.json` at the root includes `src/page` and `tests/screens`, sets `strict`, `noUncheckedIndexedAccess`, `erasableSyntaxOnly` and `noEmit`, and turns no option off. `tsrs -p tsconfig.json`, run at the root with `code-checks/node_modules/.bin` on the path, ends with a status other than 0 when a script does not fit its types.

#### Scenario: The settings of the type check

- **WHEN** `tsconfig.json` is read
- **THEN** its `include` is `src/page` and `tests/screens`, `strict`, `noUncheckedIndexedAccess`, `erasableSyntaxOnly` and `noEmit` are `true`, and no option is `false`

#### Scenario: A value that does not fit its type

- **WHEN** a TypeScript file under `src/page` gives a text to a constant of the type `number` and the type check is run
- **THEN** it names the file and ends with a status other than 0

#### Scenario: Syntax that leaves code behind when its types are taken out

- **WHEN** a TypeScript file under `src/page` holds an `enum` and the type check is run
- **THEN** it names the file and ends with a status other than 0

#### Scenario: The files of the branch

- **WHEN** the type check is run on the files of the branch
- **THEN** it ends with 0

### Requirement: The job of CI fails on a fault that a check of the scripts reports

The job `check` of `.github/workflows/check.yml` runs, after the step that installs the packages of `code-checks`, a step each for `oxlint --deny-warnings`, `oxfmt --check` and `tsrs -p tsconfig.json`. Each runs at the root with `code-checks/node_modules/.bin` on the path, and a status other than 0 of its command fails the job.

#### Scenario: The steps of the job

- **WHEN** `.github/workflows/check.yml` is read
- **THEN** the job `check` holds, after the step that installs the packages of `code-checks`, a step that runs `oxlint --deny-warnings`, one that runs `oxfmt --check` and one that runs `tsrs -p tsconfig.json`

#### Scenario: What a step may not hold

- **WHEN** those three steps are read
- **THEN** each puts `code-checks/node_modules/.bin` on the path, and none holds `continue-on-error`, `if` or `working-directory`

### Requirement: The README lists the checks of the scripts

The table of the section "Working on it" of `README.md` holds a row for each of `oxlint --deny-warnings`, `oxfmt --check` and `tsrs -p tsconfig.json`, and the section says that they need `code-checks/node_modules/.bin` on the path.

#### Scenario: The rows of the README

- **WHEN** the section "Working on it" of `README.md` is read
- **THEN** it names `oxlint --deny-warnings`, `oxfmt --check`, `tsrs -p tsconfig.json` and `code-checks/node_modules/.bin`

### Requirement: The lint reports a number without a kind

In a TypeScript file outside the ignored folders, the lint reports what the rules `no-bare-number` and `no-schema-of-a-bare-number` of `code-checks` find, such as a parameter of the type `number` and a call of `z.number()`, and ends with a status other than 0. `code-checks` owns what each of the two finds. The one exception is that of the three scripts.

#### Scenario: A new file with a declared number

- **WHEN** a new TypeScript file under `src/page`, under `tests/screens`, under `src` or at the root declares a parameter of the type `number` and the lint is run
- **THEN** it reports the line under `code-checks(no-bare-number)` and ends with a status other than 0

#### Scenario: A new file with a schema of a number

- **WHEN** a new TypeScript file under `src/page`, under `tests/screens`, under `src` or at the root calls `z.number()` and the lint is run
- **THEN** it reports the line under `code-checks(no-schema-of-a-bare-number)` and ends with a status other than 0

### Requirement: A script that imports a kind is refused by the type check

The build leaves an import in a script, and what runs the script refuses it. `tsconfig.json` names no path to `code-checks/values/`, so the type check ends with a status other than 0 on a script that imports a kind from there.

#### Scenario: A script that imports a kind

- **WHEN** a TypeScript file under `src/page` imports `place` from `code-checks/values/places` and the type check is run
- **THEN** it names the file and the module that it does not find, and ends with a status other than 0

### Requirement: The three scripts are left out of the rule on a declared number

`src/page/reader.ts`, `src/page/same_for_both_builds.ts` and `tests/screens/what-appears.ts` may declare the type `number`: the build hands each on alone, and what runs it loads no other module, so none can call the function that makes a kind. The `overrides` of `.oxlintrc.json` turn `code-checks/no-bare-number` off in these three files, and hold no other file, no pattern and no other rule. The rule on a schema of a number holds in the three.

#### Scenario: The files that the settings leave out

- **WHEN** the `overrides` of `.oxlintrc.json` are read
- **THEN** they are one entry, whose `files` are the paths of the three scripts and whose `rules` hold `code-checks/no-bare-number` as `off` and no other

#### Scenario: A number in each of the three scripts

- **WHEN** the lint reads, under the settings of the root, a text in the place of each of the three scripts that declares a parameter of the type `number` and calls `z.number()`
- **THEN** for each of the three it reports the call under `code-checks(no-schema-of-a-bare-number)` and nothing under `code-checks(no-bare-number)`
