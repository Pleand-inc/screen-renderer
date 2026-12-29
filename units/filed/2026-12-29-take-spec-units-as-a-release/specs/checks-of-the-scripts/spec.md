## MODIFIED Requirements

### Requirement: The scripts are TypeScript and the repository holds no JavaScript

Outside `code-checks/`, git tracks no file whose name ends in `.js`, `.mjs`, `.cjs` or `.jsx`, and no `package.json`. The scripts are `src/page/reader.ts`, `src/page/same_for_both_builds.ts` and `tests/screens/what-appears.ts`.

#### Scenario: The files that git tracks

- **WHEN** the files that git tracks outside `code-checks/` are listed
- **THEN** none ends in `.js`, `.mjs`, `.cjs` or `.jsx`, none is a `package.json`, and `src/page/reader.ts`, `src/page/same_for_both_builds.ts` and `tests/screens/what-appears.ts` are among them

### Requirement: The lint of the scripts takes the settings of `code-checks`

`.oxlintrc.json` at the root extends `./code-checks/oxlintrc.json` and ignores `code-checks`, `spec-units` and `target`. Outside its `overrides` it names no rule, and it holds no `plugins`, `jsPlugins` or `categories`: which rules are on is what the settings of `code-checks` say. Outside `code-checks/`, git tracks no other settings file of Oxlint, and no script holds a line that turns a rule off. `oxlint --deny-warnings`, run at the root with `code-checks/node_modules/.bin` on the path, reads each TypeScript file outside the ignored folders, and ends with a status other than 0 when it reports a finding or a warning.

#### Scenario: The settings of the lint

- **WHEN** `.oxlintrc.json` is read
- **THEN** its `extends` is `["./code-checks/oxlintrc.json"]`, its `ignorePatterns` are `code-checks`, `spec-units` and `target`, and it has no key `rules`, `plugins`, `jsPlugins` or `categories`

#### Scenario: Another settings file or a line that turns a rule off

- **WHEN** the files that git tracks outside `code-checks/` are read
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

- **WHEN** a TypeScript file at the root, under `src` or under `tests/scripts` holds a line comment and the lint is run
- **THEN** it reports the line under `code-checks(no-comments)` and ends with a status other than 0

#### Scenario: A warning

- **WHEN** the lint is run with settings that extend those of the root and set one rule to `warn`, on a file that breaks that rule alone
- **THEN** it ends with a status other than 0

#### Scenario: The files of the branch

- **WHEN** the lint is run on the files of the branch
- **THEN** it ends with 0
