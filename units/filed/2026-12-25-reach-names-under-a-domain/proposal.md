# Proposal

## Why

A suite of browser tests that runs its files beside each other against one server gives each test an address of its own, such as a random name under `localhost`, so that the server tells the tests apart by the host of a request. The names are made while the tests run, after the engine was started.

`screen-renderer engine` takes each host that the engine reaches by its whole name, so such a suite cannot hold one engine for a file of tests: it would start an engine for each name. The call that was tried on 2026-12-25 with two files of browser tests was given `*.localhost`, and the call as it was then built refuses that word.

Tried on 2026-12-25 with a build that takes the word: an engine that was lent with `--reach *.localhost` loaded a page at a name under `localhost` and at a name under that name, and did not load one at `localhost`, at `127.0.0.1` or at a name that only begins with a name under `localhost`.

## What Changes

- **A host of `--reach` may name each name under a name.** `*.` before a name stands for each name that ends with a dot and that name, at each depth. The name itself is not among them, and is reached when the call names it too.
- **A `*` anywhere else is a wrong call**, as each other word that is no host is today. So is `*.` before what ends in digits, such as `*.0.0.1`, which would stand for IP addresses.
- **Capitals name the host in small letters**, in each kind of host.

What this does not do:

- It does not change what `compare` and `hovers` reach: they take the hosts of the builds of their request.
- It does not judge how many names a word stands for. `*.localhost` stands for names of the computer itself, and a word such as `*.example.com` for names outside of it; the engine reaches what the caller names, as before.

## Impact

- The spec `lending`: the requirements "The lent engine reaches the hosts that the call names alone" and "A wrong call of the lending is refused".
- `src/lending.rs` takes the word, and `src/main.rs` and `README.md` say how a host is written.
