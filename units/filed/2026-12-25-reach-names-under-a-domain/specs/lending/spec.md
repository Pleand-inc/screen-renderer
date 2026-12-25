## MODIFIED Requirements

### Requirement: The lent engine reaches the hosts that the call names alone

Neither a page nor the engine itself SHALL reach a host other than those that `--reach` names. Each port of such a host is reached. A host that is given as `*.` before a name SHALL name each name that ends with a dot and that name, at each depth, and SHALL NOT name that name itself. A host that is given in capitals SHALL name the host of the same letters in small ones.

#### Scenario: A page that asks another host

- **WHEN** the call names 127.0.0.1, and a page there holds a picture of another IP address and a script of a name outside of the computer
- **THEN** neither is asked for

#### Scenario: A page that asks another port

- **WHEN** the call names 127.0.0.1, and a page there asks another port of it for a word
- **THEN** the page holds the word

#### Scenario: Two hosts

- **WHEN** the call names 127.0.0.1 and a name that ends in `.localhost`, and a page is opened at each
- **THEN** both load

#### Scenario: Each name under a name

- **WHEN** the call names `*.localhost` alone, and a page of one app is opened at `one.localhost`, at `two.one.localhost`, at `localhost`, at 127.0.0.1, at `notlocalhost` and at `one.localhost.example`
- **THEN** the first two load, and the app is not asked for the other four

#### Scenario: A name beside the names under it

- **WHEN** the call names `*.localhost` and `localhost`, and a page is opened at `localhost` and at `one.localhost`
- **THEN** both load

#### Scenario: A host in capitals

- **WHEN** one call names `*.LOCALHOST` and a page is opened at `one.localhost`, and another names `My-App.Localhost` and a page is opened at `my-app.localhost`
- **THEN** both load

#### Scenario: The connections of the lent engine

- **WHEN** the connections of the engine are listed every second while a page is used
- **THEN** each goes to a host that the call names

### Requirement: A wrong call of the lending is refused

A call without `--reach`, with a `--reach` without a host, with a host that is more than a name, an IP address of version 4 or `*.` before a name, or with a word that it does not know SHALL end with the status 2, print how the command is called, and start no engine. Such a name or address holds letters and digits of ASCII, `.` and `-`, and begins with a letter or a digit. The part of a name after `*.` that follows its last dot, or the whole of it when it holds no dot, holds a letter.

#### Scenario: A wrong call

- **WHEN** the call is run without `--reach`, with `--reach` as its last word, with `--reach --no-sandbox`, with a flag that it does not know, and with a word after the hosts that is no flag
- **THEN** each run ends with 2 and prints how the command is called, and no engine was started

#### Scenario: A host that is more than a host

- **WHEN** the call is given as a host `127.0.0.1:4001`, `http://127.0.0.1`, `[::1]`, `a,b`, `a b`, `a_b`, `é.localhost`, `.a` and the empty text
- **THEN** each run ends with 2 and prints how the command is called, and no engine was started

#### Scenario: A `*` that stands elsewhere than before a name

- **WHEN** the call is given as a host `*`, `*.`, `*a`, `a.*`, `a.*.b`, `*.*.a`, `*..a`, `*.localhost:4001`, `*.a,b` and `*.a b`
- **THEN** each run ends with 2 and prints how the command is called, and no engine was started

#### Scenario: A `*.` before what ends in digits

- **WHEN** the call is given as a host `*.0.0.1`, `*.127.0.0.1`, `*.1` and `*.localhost.1`
- **THEN** each run ends with 2 and prints how the command is called, and no engine was started

#### Scenario: A host of each kind

- **WHEN** the call is given `localhost`, `my-app.localhost`, `127.0.0.1` and `*.localhost`
- **THEN** each run starts the engine
