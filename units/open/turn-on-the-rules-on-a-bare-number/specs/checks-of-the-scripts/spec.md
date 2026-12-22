## RENAMED Requirements

- FROM: `### Requirement: The lint of the scripts takes the settings of `code-checks` and sets no rule of its own`
- TO: `### Requirement: The lint of the scripts takes the settings of `code-checks` and turns two of its rules on`

## MODIFIED Requirements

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

## ADDED Requirements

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
