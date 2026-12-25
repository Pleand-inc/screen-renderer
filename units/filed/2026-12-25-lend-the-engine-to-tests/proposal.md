# Proposal

## Why

A test of a web app that presses, types and reads what the page then shows needs the engine of a browser and no person. Such tests are run today in a browser with a window, or with a library that brings a browser of its own. The first shows windows to the person at the computer, shares a profile with other work and runs where that browser is installed. Each brings one more engine beside the one that this tool already holds.

The tool holds what such a test needs of an engine: one named version that it downloads and checks, a start without a window, a sound or a port, a profile of its own that is gone at the end, and a reach that ends at the hosts that it is given. It gives none of it to a caller: `compare` and `hovers` draw and tell, and no call lets a test speak to a page.

Tried on 2026-12-25 with a copy of the tool and two files of browser tests of a web app, 8 tests that press, type, go back and read roles, texts and sizes: a call that started the engine as the tool starts it and passed the messages of its protocol let those tests run with their own client, unchanged. On two computers with nothing else running, 10 runs of each way passed. The two files took 5.3 s where they took 5.9 s in the browser with a window, and 7.6 s on a computer that had no such browser. Both files at once, each with an engine of its own, passed 10 of 10 on each computer.

## What Changes

- **A call lends the engine.** `screen-renderer engine --reach <host>...` starts the engine of the version that the tool names, as the tool starts it for a comparison, and passes the messages of the protocol of the engine: each line of its standard input goes to the engine as one message, and each message of the engine is written as one line of its standard output. The engine is downloaded first when the cache does not hold it.
- **The call ends with its input.** When the standard input ends, the engine is ended, its profile is removed and the call ends with 0. An engine that ends by itself, and a caller that reads the standard output no more, end the call with 1.
- **What the start gives a comparison, it gives the caller.** No window, no icon, no question for a permission, no sound and no port; a profile of its own that starts empty; the hosts that `--reach` names and no other; the sandbox, unless `--no-sandbox` is given. A page that asks for a permission is refused, and a file that a page sends is not kept, until a message of the caller says otherwise.
- **Calls at once stand apart.** Each call has an engine and a profile of its own, so the files of a test suite can each hold one. A call that a signal stopped or that was killed leaves no engine, and the folder of its profile is cleared by a later call at its start, when that engine runs no more.
- **A host is a name or an IP address of version 4.** A `--reach` with a port, a scheme or another letter is a wrong call.

What this does not do:

- It does not press, type, wait or read. The caller does that with the messages of the protocol, in the language of its tests. The tool gives no client for any language.
- It does not read the messages. What a caller asks the engine through them is the caller's: the tool promises what the start fixes, and nothing of what a message changes after it.
- It does not hold the time of a page, as `compare` does. A caller that wants it asks the engine for it.
- It does not start the app, and knows nothing of it.
- It names no engine for a system that the tool names none for today.
- It reaches no host that is given as an IP address of version 6.

## Impact

- A new spec `lending` holds the call. The spec `command` says of the folder that a killed run left that the next run clears it once the engines of the killed one have ended.
- `src/main.rs` reads the call. A new module passes the messages. `src/engine/pipe.rs` lets that module tell the engine a message and end it at once, and gives each engine a hold on the lock of the folder that it writes into. `src/unfinished.rs` clears a folder when no run and no engine holds its lock, for `compare` and `hovers` too.
- `README.md` names the call, with what the caller gets and what the call does not do. The line "It does not press, type, scroll or give the focus" stays true of the tool, and says that a caller can do so through the call.
