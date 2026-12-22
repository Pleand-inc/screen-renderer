# Proposal

## Why

`.oxlintrc.json` turns on the two rules of `code-checks` on a bare number, `no-bare-number` and `no-schema-of-a-bare-number`, because the settings that it extends left them off. The release a2bd113 of `code-checks` turns them on in those settings. The two lines then say what the settings of `code-checks` say already, and a later change of the two rules there would be hidden here.

## What Changes

- The submodule `code-checks` moves from 24a7cb5 to a2bd113.
- `.oxlintrc.json` no longer names the two rules under `rules`. Its `overrides` keep the three scripts out of `no-bare-number`.

The lint reports the same as before: a declared number in a new file, a schema of a number in every file, and no declared number in the three scripts.

What this does not do:

- It changes no script, nothing of the build and nothing that the tool draws, reads or writes. The build writes the same scripts, byte for byte.
- It changes nothing of `code-checks`.

## Capabilities

- Modified: `checks-of-the-scripts`.

## Impact

- The submodule `code-checks`, `.oxlintrc.json` and the test of the settings in `tests/scripts/settings.rs`.
- The release also lets the search for comments read Scheme files, of which this repository holds none.
