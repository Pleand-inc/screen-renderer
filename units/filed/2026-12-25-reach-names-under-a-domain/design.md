# Design

## Context

- `Host::named` of `src/lending.rs` takes a word of `--reach` when it holds letters and digits of ASCII, `.` and `-` and begins with a letter or a digit. `Engine::started` of `src/engine/pipe.rs` writes each host into the flag `--host-resolver-rules` of the engine, as `EXCLUDE <host>` after a rule that maps each host to nothing.
- That flag of the engine takes a pattern of a host, in which `*` stands for any letters. It is the reason for which a comma is refused in a host: a comma begins another rule.
- The levels of design that this change touches are the code and the architecture: what a word of the call means, and what the caller may name.
- Tried on 2026-12-25 with a build in which `Host::named` takes `*.` before a name, a server at a port of 127.0.0.1, and an engine lent with `--reach *.localhost`: a page at `a1b2c3.localhost` and one at `deep.a1b2c3.localhost` loaded; one at `localhost`, at `127.0.0.1` and at `a1b2c3.localhost.example` ended with `net::ERR_NAME_NOT_RESOLVED`.

## Decisions

### `*.` before a name stands for each name under it

- A host of `--reach` is a name, an IP address of version 4, or `*.` before a name. The word goes into the rule of hosts as it is written.
- Reason: a suite of tests that makes an address for each test while it runs cannot name them when the engine starts, and holds one engine for a file. The engine already reads such a pattern in its rule.
- The name itself is not among the names that the word stands for. Reason: that is how the engine reads the pattern, and a caller that wants both names both.
- Rejected: a call that reaches each host. It would break what the spec `engine` says of the network, as the design of the call says.
- Rejected: `*` at any place of a word. The one case that a caller has is each name under a name, and a pattern such as `*a` or `a.*` would stand for names that end or begin alike and belong to other owners.
- Rejected: a limit on the name after `*.`, such as `localhost` alone. The call does not judge a whole name either: a caller may name a host outside of the computer, and the engine reaches what the caller names.

### A `*` elsewhere is a wrong call

- `*`, `*.` without a name, and a `*` after the first two letters end the call with 2, as each other word that is no host.
- Reason: the word is checked before it goes into a rule in which each letter means something, and a word that the call does not understand starts no engine.

### What follows `*.` ends as a name ends

- The part after the last dot of what follows `*.`, or the whole of it without a dot, holds a letter. `*.0.0.1` is a wrong call.
- Reason: the pattern of the engine compares letters, so `*.0.0.1` would stand for each IP address that ends so, such as 127.0.0.1 and 10.0.0.1, and the word is for the names under a name. The last part of a name of the DNS is never digits alone, so the rule refuses no name. That such a word reaches those addresses is a reading of the pattern and was not run.
- Rejected: taking the word, and saying in the README what it reaches. A caller that wrote it for a name under an address would reach hosts that it did not name.

### Capitals name the host in small letters

- A host in capitals is taken, and reaches the host of the same letters in small ones. Nothing in the code does it: the engine compares the rule without regard to capitals, which the test of the scenario shows. Run on 2026-12-25 before any code for it was written: `--reach *.LOCALHOST` loaded `one.localhost`, and `--reach My-App.Localhost` loaded `my-app.localhost`.
- Reason: names of the DNS are compared without regard to capitals.
- Rejected: refusing a capital. A caller that copies a name as a person wrote it would get a wrong call for a name that is right.

## Scenario review

Searched: 2 requirements with 9 scenarios. The run returned 10 clauses, 3 of them shown in part and none without a scenario, and 2 behaviors.

Ended: 2026-12-25T10:27:44Z

Cut:

- Nothing was cut. The delta modifies two requirements of the spec `lending`, keeps each scenario of the main spec under its name, and adds one scenario for each alternative that the new sentences bring: "Each name under a name" and "A `*` that stands elsewhere than before a name". The scenario "A host of each kind" names `*.localhost` beside the three kinds that it held.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| "each name that ends with a dot and that name", for a name that ends with the name without the dot and for one that only begins with a name under it | | "Each name under a name" names `notlocalhost` and `one.localhost.example`. For these two the test cannot tell the rule from the resolver of the computer, which knows neither name |
| "Each port of such a host is reached", for a name that the call names beside the `*.` over it | | "A name beside the names under it" |
| "holds letters and digits of ASCII, `.` and `-`", for a letter outside of ASCII, for `_`, and for a port, a comma and a space after `*.` | | "A host that is more than a host" names `a_b` and `é.localhost`; "A `*` that stands elsewhere than before a name" names `*.localhost:4001`, `*.a,b` and `*.a b` |
| A call given `*.0.0.1` starts the engine, which then reaches each IP address that ends so | "`*.` before a name stands for each name that ends with a dot and that name" of the proposal: an IP address is no name under a name. The requirement now says that what follows `*.` ends in a part with a letter | "A `*.` before what ends in digits" |

Asked:

- None. A call given a host in capitals was returned as a behavior that starts the engine and loads nothing. Run, it loads the page. Names of the DNS are compared without regard to capitals, so the requirement now says it and the scenario "A host in capitals" shows it; the decision is "Capitals name the host in small letters".

Dropped:

- None.

Not searched: the sentences on capitals and on what follows `*.`, and the scenarios "A name beside the names under it", "A host in capitals" and "A `*.` before what ends in digits".
