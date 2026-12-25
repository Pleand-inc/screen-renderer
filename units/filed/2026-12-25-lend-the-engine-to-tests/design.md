# Design

## Context

- `Engine::started` of `src/engine/pipe.rs` starts the engine with the flags that the specs `engine` and `pictures` rest on: `--remote-debugging-pipe`, no sound, a `--user-data-dir` inside a folder that the caller of the function gives, and `--host-resolver-rules` that map each host but the given ones to nothing. The engine reads its messages from one pipe and writes them to another, each ended by a zero byte. A thread reads what the engine writes into an `Inbox`.
- `compare` and `hovers` are the only callers. They build their requests from the hosts of the two apps of a request, and hold the engine for the length of a run.
- `Unfinished::beside` of `src/unfinished.rs` makes a folder with a name of its own beside a target, holds a lock in it while the run lives, and clears the folders of runs that have ended.
- `src/main.rs` prints an answer on the standard output and a failure on the standard error, and ends with 0, 1 or 2.
- The levels of design that this change touches are the code and the architecture: the call is a boundary through which another program holds the engine. The domain read is headless Chrome of the harness.
- Tried on 2026-12-25 in a copy of the tool, with a call that started the engine through `Engine::started` and passed the messages. A client of 573 lines in the language of the tests of a web app ran 8 tests of two files over it, which press, type, go back and read roles, texts and sizes. On a computer of 18 cores with nothing else running, 10 runs a way: 5.26 s in the middle for the two files where the browser with a window took 5.88 s, and 4.95 s for both files at once. On one of 6 cores without that browser: 7.55 s, and 7.17 s for both at once. Each run passed.
- Probed on the same day with that copy: a line that is no JSON is answered by the engine with an error of its own and the next message is answered; a picture is one line; a page at a name that ends in `.localhost` loads when that name is given; a message that is written as the input closes gets no answer, and the call ends with 0.

## Decisions

### The call passes the messages of the protocol of the engine

- `screen-renderer engine` starts the engine and passes each message between the caller and the engine, and does nothing else with a page.
- Reason: what a test does with a page differs from test to test, and each step of it is a message of the protocol. The tool then holds what it holds for a comparison, which is the start of the engine, and the caller holds its steps in the language of its tests. The trial needed 103 lines for the passing.
- Rejected: calls of the tool that press, type and wait. Each test needs to run a function of its own in the page beside them, so the messages would have to pass too, and the tool would hold a second way to do what a message does.
- Rejected: printing the path of the engine and its flags, for the caller to start it. Each caller would then copy the flags, and what the spec `engine` says of a window, of a port and of the reach would be kept by the callers.
- Rejected: a port of the engine for the caller. The spec `engine` says that the engine listens on no port, and a port can be reached by each program of the computer.
- Cost: the caller writes a client of the protocol, or takes one. The tool gives none.

### A message is a line

- A message to the engine is one line of the standard input, and a message of the engine one line of the standard output. The call puts the zero byte of the pipe in place of the end of a line, and the end of a line in place of the zero byte.
- Reason: a message of the protocol is JSON, which holds no end of a line outside a string and writes one inside a string as `\n`. A caller reads lines with what each language has.
- The call writes a message out as soon as it has it. Reason: a test waits for an answer before its next step.

### The call does not read the messages

- The call changes no byte and looks into no message.
- Reason: the protocol changes with the version of the engine, and a call that read it would have to follow it. What the tool promises of the engine is fixed at its start, by its flags.
- Cost: a caller can ask the engine for what the tool never asks, such as to let a download through. The spec says what the start fixes, and the README says that the rest is the caller's.
- A line that is no message is passed too. The engine answers it with an error of its own, which the trial showed.

### The standard output holds the messages alone

- What the tool itself says, such as that it downloads the engine or why it failed, goes to the standard error.
- Reason: a caller parses each line of the standard output as a message.

### The call ends when its input ends

- The end of the standard input ends the engine and the call, with 0. No message ends the call.
- Reason: a caller that ends, by itself or killed, closes the pipe, so a call never outlives its caller, and the caller needs no last word.
- The call waits for no answer at the end. Reason: the engine sends events without being asked, so the call cannot know that nothing more comes. A caller that wants an answer reads it before it closes the input.
- An engine that ends while the input is open ends the call with 1 and with what the engine said. Reason: the caller's next message would get no answer, and the status tells a test runner why. A message of the caller that closes the engine ends the call so too, since the call does not read the messages.
- Rejected: starting the engine anew, as `compare` does for a screen. The pages and the cookies of the caller are gone with the engine, and the caller has to know.
- A message that cannot be written on the standard output ends the engine and the call, with 1. Reason: a caller that reads no more cannot use the engine, and an engine without a reader would run until the input ends. The copy of the trial did so.
- An input that ends while the engine is installed lets the install end, and the call then ends with 0. Reason: an install that is cut off is done anew by the next call, and one that ends serves it.
- A signal ends the call as it ends a program that sets no handler, so its status is not 0, and the engine ends with the pipe. Reason: `compare` ends so, and a caller that stops the call by a signal can tell it from an end by the input. The folder of the profile stays then, and the next call clears it.
- A call that ends by itself kills its engine. After a signal or a kill the call does nothing more, and the engine ends when it meets its closed pipe. The spec names no time for that end. Reason: measured on 2026-12-25 on a computer of 10 cores, the engine ended within a second in 560 of 560 ends at a load of about 45, and took up to 11.2 seconds at a load above 80, so a time in the spec would hold the computer and not the tool.
- Rejected: a process beside the call that kills the engine when the call is gone. In a copy it ended the engine in at most 128 ms against 532 ms, in 320 kills each. It is one more process for each call, which a kill can end too, and it was not measured at the load at which the pipe was slow.
- The last messages of the engine have a second to go out when the call ends. Reason: a caller that closed the input and reads no more would hold the call.

### The caller names the hosts

- `--reach <host>` names one host, and is given once for each. At least one is needed.
- Reason: `compare` takes the hosts from the two apps of its request, and this call has no request. A call that reached every host would break what the spec `engine` says of the network.
- A host is a name or an IP address of version 4: letters and digits of ASCII, `.` and `-`, with a letter or a digit first. Each other word is a wrong call. Reason: the host goes into the rule of hosts of the engine, in which a comma begins another rule, so a word with one could map a name to another computer. A host with a port or a scheme started the engine in the trial copy and reached nothing, which a caller would meet as a page that does not load. A flag after `--reach` was taken as a host.
- An IP address of version 6 is refused. Reason: the engine of the trial copy that was given `[::1]` did not reach a page at that address. Cost: an app that listens on such an address alone is given a name.

### What a page is refused stays refused until the caller says otherwise

- A page that asks for a permission is refused, and a file that a page sends is not kept. The call sets neither: the engine does so without a window, which the trial copy showed for the place of the computer, the camera, notifications and a file to keep.
- Reason: a test that needs one of them asks the engine for it with a message, and a test that does not is not held up by a question and leaves no file on the computer.

### The profile is a folder of the system's temporary folder

- The call makes its folder with `Unfinished::beside`, beside one fixed name in the temporary folder of the system, and discards it at its end.
- Reason: the function gives each call a name of its own, holds the lock that tells a living call from an ended one, and clears what a killed call left. `compare` keeps its profile inside the folder of `--out`, which this call does not have, so a call clears no folder of a comparison.

### An engine holds the lock of the folder that it writes into

- A run holds the lock of its folder shared, and each engine is started with a hold of its own on that lock as its standard output, which each process that the engine starts inherits. A folder is cleared when nothing holds its lock: by a later run at its start, and by the run itself at its end, which lets its own hold go and waits for those of its engines for up to 20 seconds. A run whose engine holds the lock longer ends with a failure that names the folder, and a later run clears it. The shell that starts the engine opens the file of what the engine says, since the three places that a start has for a file are taken by the two pipes and the hold.
- Reason: a process of an engine that ends still writes into its profile, and makes the folders of that path anew when they are gone. On Linux, a folder that a later call had cleared stood there again, without a lock, which no run clears: in 8 of 10 runs of the test of the stopped calls, and once in the check of the pull request after a call that ended by itself. With the hold, that test failed in 0 of 40 runs, and the tests of the call in 0 of 12. Read on 2026-12-25 on Linux and on macOS: each process of the engine, the ones for the pages, the network and the drawing among them, has the standard output that the engine was started with.
- `compare` and `hovers` start their engines through the same function, so the folder that a killed run of theirs left is cleared by a run that starts after its engines have ended, and is left by one that starts before.
- Rejected: to try the removal again while the folder is not empty, which the unit held first. It cleared a folder that an engine then made anew. Rejected: a process group for each engine, which the call kills and waits for, as libraries that drive a browser do. A later call would need the group of a killed call written down, and a way to tell that group from another that got its number. Rejected: to find the processes of an engine by their command lines. On macOS the processes that an engine starts do not carry the folder in theirs.

### One call holds one engine

- A caller that wants several engines runs several calls.
- Reason: calls at once need nothing from each other, and a test runner already runs its files as processes. In the trial each file of tests held one call, and a browser context of the engine for each test kept the cookies of the tests apart.

## Risks

- The protocol is that of one version of the engine. A caller's client can break when the tool names a newer engine. The version is printed by `--version`, and a change of it is a change of the tool that the caller takes when it takes the new tool.
- The tests that were tried are 8, of one app. A test that needs what the engine gives only with a window, or a download, was not tried.
- The call was not run on Linux in the trial. `compare` runs there with the same start.

## How it is tested

- Each scenario of the delta has a test that runs the call and speaks to it over its pipes, with pages that the test writes and serves, as the tests of the spec `engine` do.
- The scenarios on the window, the profile, the reach and the sandbox are those of the spec `engine`, run through the call in place of a comparison.
- The scenarios of the specs that the tool holds stay and pass.
- The scenarios on an engine that ends at its start and on an engine that does not arrive put a program or an archive of the test in the place of the engine, as the tests of the spec `engine` do.

## Scenario review

Searched: 12 requirements with 23 scenarios. The run returned 34 clauses, 21 of them not shown or shown in part, and 9 behaviors.

A second run searched the 2 requirements that changed when the unit was opened again, "The folder of a stopped call is cleared by a later one" of `lending` and "What a killed run was writing is cleared by the next" of `command`, with 5 scenarios. It returned 8 clauses, 2 of them not shown or shown in part, and 4 behaviors.

Ended: 2026-12-25T07:21:41Z

Ended: 2026-12-25T09:33:19Z

Cut:

- Written: the delta makes the spec `lending` with its requirements, since the call is new.
- Split: "The call ends with its input" held three behaviors. It keeps the end of the input (the status 0, no wait for an answer, a line without its end). "An engine that ends by itself ends the call" took the status 1, and "A wrong call of the lending is refused" the status 2, each with its scenario.
- Split: "A call that ends leaves no engine and no folder" became "A call that ends leaves no engine" and "The folder of a killed call is cleared by a later one".
- Written: the scenario "A call beside one that runs", for the clause that a folder of a running call is left.
- Written: the scenario "An input that ends before an answer", for the clause that no answer is waited for.
- Reworded: the scenario "An input that ends in the middle of a line" no longer says that a message written just before the end is answered. A probe of the trial copy showed that it is not.
- Taken out: nothing. No scenario joins two requirements.
- Reworded, after the unit was opened again: the requirement "The folder of a stopped call is cleared by a later one" of the spec `lending` says that the later call starts after the engine of the stopped one has ended, and that a folder whose engine still runs is left. Reason: an engine that ends made the cleared folder anew.
- Reworded: its scenario "A call after one that was stopped" runs each call after the engine of the one before it has ended.
- Written: the scenario "A call while the engine of a killed one still runs", for the clause that a folder whose engine still runs is left.
- Written: the delta of the spec `command`, which modifies "What a killed run was writing is cleared by the next" with the same condition, and its scenario "A run after one that was killed" runs the second run after the engines of the first have ended. The scenario "Two runs with one folder" is kept as the main spec holds it.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The program that is started, where the version alone was shown | | "The engine that a page tells" names `HeadlessChrome` |
| A start that leaves out a setting of a comparison | "with the settings that a comparison starts it with, the hosts apart", after the proposal's "as the tool starts it for a comparison" | "A setting of a comparison" |
| A cache that holds another version alone | | "A call without the engine" names it |
| An install that fails | "An engine that cannot be installed SHALL end the call with the status 1 and with the reason on its standard error" | "An engine that does not arrive" |
| "at once", which a line held back for seconds passed | reworded to "without waiting for another message or for the end of the input" | "A message and its answer" asks for the answer while the input is open and no line follows |
| The order of the messages | | "Messages in a row" |
| No byte of a message changes | | "Letters outside ASCII and escapes"; the order of the keys of a message is not shown |
| Nothing else on the standard output | | "A message and its answer" asks that each line is a message of the engine |
| No sound | | "What appears while a page is used" asks that the engine was started without sound |
| Storage other than `localStorage` | | "A page that counts its visits" names a database of IndexedDB |
| The engine itself reaches no other host | | "The connections of the lent engine" |
| What the engine said is printed on the standard error | | "What the engine said" |
| The engine is ended when the input ends | | "An input that ends" asks that no engine runs |
| A whole message without the end of its line | | "An input that ends in the middle of a line" names it and asks what the engine is given |
| An engine that ends on its own, where a killed one alone was shown | | "An engine that ends" names a message that closes it |
| A `--reach` that another flag follows, and a word that is no flag | | "A wrong call" names both |
| A signal other than SIGINT, SIGTERM and SIGKILL | | "Each end" names SIGHUP |
| The folder of a profile stays after a signal | "When the call ends by itself, the folder SHALL be gone", and "The folder of a stopped call is cleared by a later one" | "A call after one that was stopped" |
| A later call that clears at its end alone, so that the folders of a caller that stops each call by a signal pile up | "SHALL be cleared by a later call at its start", which the second search added to the requirement of `lending` and of `command` | "A call after one that was stopped" asks that one folder is left after the second call was killed |
| The folder of a call that was stopped before it had an engine | "when no engine of the call that left it runs then", in place of a sentence that named the end of an engine | "A call after one that was stopped", which the sentence treats alike |
| A run that clears the folder of a killed one at once, while an engine of it still runs | "SHALL leave one into which another run still writes or whose engine still runs", in `command` | "A run while the engines of a killed one still run" |
| A run writes into a folder beside that of `--out`, and the beginning of its name | | "A run after one that was killed" names the place and the beginning of the name |

Asked:

- None was asked apart. Six behaviors that nothing written answered are answered by the Decisions of this design, and stand in the proposal that is put up for approval: a caller that closes the standard output ("The call ends when its input ends", with the requirement "A caller that reads no more ends the call"); a page that is given a permission without a question, and a file that a page sends ("What a page is refused stays refused until the caller says otherwise"); a host with a port or a scheme ("The caller names the hosts"); an input that ends during the download, and the status after a signal ("The call ends when its input ends").
- Not asked, from the second search: a run clears a folder beside `--out` that a run with another `--out` left, when its name begins with the name of `--out` and a dot, ends with `.unfinished` and nothing holds its lock, and removes such a folder of a person when it is empty. The tool did so before this unit, and the unit does not change it.

Dropped:

- "SHALL neither read nor write a profile of a browser of the user", for an engine that reads such a profile beside its own folder: the engine opens the one profile that it is given at its start, and "Where the engine writes" shows that folder.
- An engine that ends at its start for a cause other than its sandbox: "What the engine said" shows it, under "An engine that ends by itself ends the call", which now names the start.
- A call that clears the folder of the profile of a running comparison: the folders of a call stand beside a name of their own in the temporary folder of the system, and the spec `command` says of the same clearing that a folder into which another run still writes is left.
- A system other than macOS in "What appears while a page is used": the scenario of the spec `engine` that it follows names macOS alone, and the lists that it reads are those of macOS.

Not searched: the scenarios and the sentences of the table above, the requirement "A caller that reads no more ends the call", and the scenarios "What a page that asks is told", "A page that sends a file", "An input that is closed from the start", "A host that is more than a host" and "A host of each kind". The scenario "Each end" was reworded when the call was built and names no time, as the section on the end of the call says; it was not searched again. Of the second search: the scenario "A run while the engines of a killed one still run" and the sentences that the table names.
