# lending

## Purpose

A caller that tests a web app can borrow the engine of the tool: the call `engine` starts it as the tool starts it for a comparison and passes the messages of its protocol, so that a test speaks to a page without a browser of its own.

## Requirements

### Requirement: The call lends the engine of the version that the tool names

`screen-renderer engine --reach <host>...` SHALL start `chrome-headless-shell` in the version that the code names, with the settings that a comparison starts it with, the hosts apart. When the cache does not hold that version, the call SHALL say on its standard error that it downloads it, and install it before it starts it, as the spec `engine` says of `install`. An engine that cannot be installed SHALL end the call with the status 1 and with the reason on its standard error.

#### Scenario: The engine that a page tells

- **WHEN** the call is run and a message asks the engine for its version
- **THEN** the answer names `HeadlessChrome` with the version that `screen-renderer --version` prints for the engine

#### Scenario: A setting of a comparison

- **WHEN** a page that is higher than its window tells the width of its window and the width that its content has
- **THEN** the two are the same, as in a comparison, which hides the scrollbars

#### Scenario: A call without the engine

- **WHEN** the call is run with an empty cache, and with a cache that holds another version alone
- **THEN** in each run the standard error says that it downloads the version, the standard output holds no line of that, a message that follows is answered, and the other version is still in the cache

#### Scenario: An engine that does not arrive

- **WHEN** the call is run with an empty cache, and the host answers with an archive in which one byte differs
- **THEN** the call ends with 1, its standard error names the version and says that the SHA-256 is another one, its standard output is empty, and the cache holds no engine of that version

### Requirement: The messages pass as they are

Each line of the standard input of the call SHALL be given to the engine as one message, and each message of the engine SHALL be written as one line of the standard output, in the order in which it came, without waiting for another message or for the end of the input. The call SHALL change no byte of a message and write nothing else on its standard output.

#### Scenario: A message and its answer

- **WHEN** a line asks the engine for its targets, with an id, and no other line follows
- **THEN** one line of the standard output holds the answer with that id while the input is open, and each line of the standard output is a message of the engine

#### Scenario: Messages in a row

- **WHEN** twenty lines ask the engine for its version, with the ids 1 to 20, written at once
- **THEN** the answers come in the order of the ids

#### Scenario: Messages that the engine sends by itself

- **WHEN** lines open a page, turn on the events of its life and send it to an address of a host that is reached
- **THEN** the standard output holds the events of the load, each a line, before the input is closed

#### Scenario: A message that is long

- **WHEN** a line asks a page for a picture of 1,440 by 4,000 pixels
- **THEN** the answer is one line that holds the whole picture

#### Scenario: Letters outside ASCII and escapes

- **WHEN** a line asks a page to give back a text that holds letters outside ASCII, written as they are and as escapes, an escaped line break and an escaped quote
- **THEN** the answer holds that text

#### Scenario: A line that is no message of the protocol

- **WHEN** a line holds text that is no JSON, and the next line is a message
- **THEN** the call does not end, and the message is answered

### Requirement: The lent engine shows nothing to a person

While the call runs, the engine SHALL open no window, put no icon into the Dock, ask for no permission, play no sound and listen on no port. A page that asks for a permission SHALL not be given what it asks for, unless a message of the caller grants it.

#### Scenario: What appears while a page is used

- **WHEN** messages open a page on macOS that asks for the place of the computer, for its camera and to send notifications and plays a sound, and the windows with those of the system, the programs of the Dock and the ports that are listened on are listed every second
- **THEN** no list holds one of the engine, and no window that asks for a permission, and the engine was started without sound

#### Scenario: What a page that asks is told

- **WHEN** a page asks for the place of the computer and for its camera, and reads whether it may send notifications
- **THEN** it is told that the place and the camera are refused and that notifications are denied

### Requirement: The lent engine has a profile of its own

The engine of a call SHALL start with no cookie and with empty storage, in a folder of its own that the call makes. The engine SHALL neither read nor write a profile of a browser of the user, and SHALL write no file outside of its folder unless a message of the caller asks for it. When the call ends by itself, the folder SHALL be gone.

#### Scenario: A page that counts its visits

- **WHEN** a page counts its visits in a cookie, in `localStorage` and in a database of IndexedDB and writes the three, and is opened by one call and then by a second
- **THEN** it writes 1, 1 and 1 in each call

#### Scenario: Where the engine writes

- **WHEN** a call has ended with its input
- **THEN** the engine was given a folder of its own for its profile, and that folder is gone

#### Scenario: A page that sends a file

- **WHEN** a page is sent to an address that answers with a file to keep, under a name of its own
- **THEN** the folder of the downloads of the user and the folder in which the call was run hold no file of that name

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

### Requirement: The sandbox of the lent engine is left out only when it is asked for

The engine SHALL run in its sandbox, unless the call is given `--no-sandbox`. When the engine ends with a word on its sandbox, the call SHALL name `--no-sandbox` on its standard error.

#### Scenario: A system that gives no sandbox

- **WHEN** the engine ends at its start with a word on its sandbox
- **THEN** the call ends with 1, and its standard error holds that word and names `--no-sandbox`

#### Scenario: The flag

- **WHEN** the call is given `--no-sandbox`, and is not
- **THEN** the engine is started without its sandbox in the first run alone

### Requirement: The call ends with its input

When the standard input of the call ends, the call SHALL end the engine and end with the status 0, without waiting for an answer that has not come. A line without its end at the end of the input SHALL not be given to the engine. An input that ends while the engine is installed SHALL end the call with 0 when the engine is installed.

#### Scenario: An input that ends

- **WHEN** the input is closed after a message was answered
- **THEN** the call ends with 0, the standard error is empty, and no engine that it started runs

#### Scenario: An input that ends in the middle of a line

- **WHEN** the input holds a message, then a whole second message without the end of its line, and ends
- **THEN** the engine is given the first alone

#### Scenario: An input that ends before an answer

- **WHEN** the input gets a message that asks a page to wait 5 seconds before it answers, and is closed at once
- **THEN** the call ends with 0 within 2 seconds

#### Scenario: An input that is closed from the start

- **WHEN** the call is run with an empty cache and with its input closed
- **THEN** it ends with 0, and the cache holds the engine

### Requirement: An engine that ends by itself ends the call

When the engine ends while the input is open, at its start or later, the call SHALL end with the status 1 and say on its standard error that the engine ended, with what the engine said.

#### Scenario: An engine that ends

- **WHEN** the engine is killed while the input is open, and in a second run a message asks the engine to close
- **THEN** each call ends with 1 and its standard error says that the engine ended

#### Scenario: What the engine said

- **WHEN** an engine writes a word on its standard error and ends at its start
- **THEN** the call ends with 1, its standard error holds that word, and its standard output is empty

### Requirement: A caller that reads no more ends the call

When a message of the engine cannot be written on the standard output, the call SHALL end the engine and end with the status 1.

#### Scenario: An output that is closed

- **WHEN** the caller closes the standard output of the call and leaves the input open, and a line asks the engine for its version
- **THEN** the call ends with 1, and no engine that it started runs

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

### Requirement: A call that ends leaves no engine

When the call ends, is stopped by a signal or is killed, no engine that it started SHALL run on. A call that a signal stopped SHALL not end with the status 0.

#### Scenario: Each end

- **WHEN** the call ends by itself, is stopped with SIGINT, with SIGTERM and with SIGHUP, and is killed with SIGKILL while a page is open
- **THEN** after each end the engine that it started ends with nothing else done to it, and the status after each signal is not 0

### Requirement: The folder of a stopped call is cleared by a later one

A folder of a profile that a call left which a signal stopped or which was killed SHALL be cleared by a later call at its start, when no engine of the call that left it runs then. A folder that a running call uses, and one whose engine still runs, SHALL be left.

#### Scenario: A call after one that was stopped

- **WHEN** a call is stopped with SIGTERM and a second is killed with SIGKILL, each while a page is open, and a third call is run and ended, each call after the engine of the one before it has ended
- **THEN** after the second was killed one folder of a profile is left, and after the third none of the three

#### Scenario: A call while the engine of a killed one still runs

- **WHEN** a call is killed with SIGKILL while its engine is stopped with SIGSTOP, a second call is run and ended, and after that engine was killed and has ended a third call is run and ended
- **THEN** after the second the folder of the first is still there, and after the third no folder of a profile of the three is left

#### Scenario: A call beside one that runs

- **WHEN** a second call starts and ends while a first one has a page open
- **THEN** the folder of the first is still there, and the first still answers a message

### Requirement: Calls at once stand apart

Each call SHALL have an engine and a folder of a profile of its own, also when several run at once.

#### Scenario: Two calls at once

- **WHEN** two calls run at once, each opens a page that writes a cookie of its own, and the first is ended
- **THEN** each page reads its own cookie alone, the second call still answers a message after the first has ended, and its folder is still there
