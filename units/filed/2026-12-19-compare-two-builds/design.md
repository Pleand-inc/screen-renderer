# Design

## Context

- The rules of the comparison were used for a web app of 659 screens, in a script in TypeScript that drew with another browser. The figures of the proposal and of this design come from trials of that app on one Mac with 10 cores, on 2026-12-19, with scripts that are not the code of this unit.
- The facts on the engine were read in its code and in its documents, and those marked "run" were run with version 160 on macOS on arm64.

## Goals / Non-Goals

Goals:

- One program that an agent starts with one file and that ends with one folder.
- A run on hundreds of screens comes to its end, also while other work runs on the computer.
- Nothing appears before the person at the computer.
- Nobody needs to know one app of ours to use it or to change it.

Non-Goals:

- An engine of our own, a verdict, a page for a person, a press or a key in a screen.

## The parts

| Part | What it does |
| --- | --- |
| `main.rs` | Reads the words of the call, prints, and gives the status |
| `lib.rs` | One comparison from the request to the folder |
| `request.rs` | The request as a type, and what it refuses |
| `unfinished.rs` | The folder that a run writes into, which gets its name at the end, and what a killed run left |
| `engine/archive.rs` | The version, the four archives with their SHA-256, the download and the unpacking |
| `engine/pipe.rs` | Starts the engine and speaks with it, one message at a time |
| `engine/traffic.rs` | What the events of the engine tell of a page: its load, its requests, its status |
| `engine/base64.rs` | Reads a picture out of an answer |
| `page/mod.rs`, `page/questions.rs` | One page: its context, its cookies, its look, its load, its rest and its picture, and the messages for them |
| `page/same_for_both_builds.js` | What runs in a page before it: the clock and the random numbers |
| `page/reader.js` | What is asked of a page: whether it rests, its elements and the places of words |
| `resting.rs` | When three pictures in a row agree |
| `screen.rs` | One screen: its first, second and third load, and what they show |
| `run.rs` | Shares the screens among the engines, and what a screen without a picture costs |
| `place.rs`, `points.rs` | Two pictures: the squares that changed, the parts, and the cuts |
| `elements.rs` | Two trees of elements: the pairs and the differences |
| `words.rs` | Two texts: the words that changed, and the same word without its particle |
| `materials/` | Gathers what was found, numbers it and writes the folder |

`points.rs`, `elements.rs`, `words.rs` and `resting.rs` know neither the engine nor a file. They take values and give values, and hold most of the rules, so many scenarios are tested without an engine.

## Decisions

### The engine is that of Chrome, and all that is around it is ours

- Reason: a fact on a line break or a width is worth telling only when the screen is drawn as people see it.
- Rejected: an engine of our own, or a small one of another project. The pages of Lightpanda, Obscura and tinybrowser say that their pictures are approximate, differ from Chromium, or load slower.
- Rejected: `chrome --headless`. It took 35 seconds for 96 pictures where this engine took 22 to 23, and a maintainer of Puppeteer recommends this engine where several pages are taken at once.
- Cost: a version to raise with each security release, and four SHA-256 with it, since Chrome for Testing publishes none.

### One engine for each lane, each owned by one thread

- Reason: the pipe answers in the order of the engine, and one thread that owns its engine asks and waits, without a value that threads share. An engine that hangs stops its own lane alone.
- Rejected: one engine with several pages. It needs a part that sorts the answers to the pages.
- Cost: the memory of more engines. On the app of 659 screens in three looks, four engines took at most 1.6 GB where nothing changed and 3.4 GB where each screen changed, so the number of lanes stays at four. The comparison of one engine with four pages was not measured.

### The engine gets its pipe through the shell of the system

- Reason: the standard library of Rust hands a child only its three standard streams. `/bin/sh -c 'exec "$0" "$@" 3<&0 4>&1 </dev/null >/dev/null'` makes of two of them the descriptors 3 and 4 that the engine reads. Run: the engine answered, opened no port, and ended 37 ms after the pipe was closed, so that it also ends when the tool is killed.
- Rejected: the crate `command-fds`, which brings 10 other crates, and code marked `unsafe`.
- Rejected: a port, which other programs of the computer could reach.
- Cost: not on Windows.

### Requests to other hosts find no address

- Reason: `--host-resolver-rules` with `MAP * ^NOTFOUND` and an exception for the host of each app refused another name and another IP address. Run.
- Cost: another port of the same host is reached. An app may ask its own server there.
- The rule also holds back what the engine asks by itself: a test lists the connections of the engine and of its processes while pictures are taken, and finds those to the two apps alone.

### One load gives the pictures of all looks

- Reason: 1,977 pictures took 146 seconds in this way, with the elements read, and 308 with a load for each look. Of the pictures of the two ways, 1,971 differed in no point by more than 8 steps, and the other 6 in 10 to 89 points.
- Cost: a part that a screen draws only when it is loaded in another look than the first is missed. The proposal and the readme say so.

### A page rests when no request of it is open either

- Reason: a screen that draws its data with a request stands still while it waits, and both first pictures would show the place that is still empty. A change in the data would be missed in silence.
- Cost: a page that holds a request open takes 5 seconds at its first picture. The run of the whole app, below, waits so.
- Rejected: to wait longer at each page. 300 ms more at each of the 1,977 pictures of one build, four at once, are two and a half minutes.

### A build is loaded a third time only where its own two pictures differ

- Reason: a value that the server writes anew differs at both loads, and would be told as a change. The two pictures of one build show it.
- Rejected: to load each changed screen twice more. On a change of each screen that is as much work again.
- Such a part is told, and not left out, since a change may stand under it.

### Each place is one on the whole picture

- Reason: a word that the cut does not reach has a place too, and places of words, elements and cuts are told in one way. The place of the cut stands beside them, so that a page that shows the cut takes the one from the other.

### A picture may take 60 seconds

- Reason: with the engine held on slow cores a picture took up to 12 seconds, and an earlier script ended a run at 15.
- A screen that gives none twice is named and passed over. Ten first loads without a picture cost ten minutes at most, and after the eleventh the run ends, since the computer or the engine is then at fault.

### A screen that cannot be compared is named, and the run goes on

- Reason: the facts on the other screens hold, and the caller knows whether one that is missing matters.
- Rejected: to leave out such a screen in silence. An agent would take it for unchanged.

### The engine draws each page whole before its picture

- Reason: with `--disable-partial-raster` off, two copies of one build compared on 659 screens told 7 changes where nothing changed, each of up to 19 points by up to 28 steps on the same three places of one kind of screen, and a second run told others. With it, three runs of the 179 screens of that kind told none, and one run without it told three again.
- It also took less memory: at most 0.9 to 1.3 GB on those screens, where the runs without it took 1.8 to 2.2 GB. The time stayed about the same.

### The second pictures of both builds are taken in turn

- Reason: three pictures that agree have 250 ms between them. While one build waits, the picture of the other is taken.
- Cost: two pages are open at once in each lane.

### What does not fit is told of the innermost element

- Reason: an element that stands out of its card also makes the card wider than its place, and the card around that one. The facts name the one that has to be changed.
- An overflow of one pixel counts as none, since widths are rounded to whole pixels.

### A layout counts for the parts that it moved

- Reason: the gap of a list explains why the rows stand elsewhere, though they lie inside the list. A layout that moved nothing in a part does not explain that part.

### The same change is found by the points that differ, not by its part

- Reason: a part lies on squares of 24 pixels, so one mark at three places gave parts of three sizes. The exact box of the points that differ is the same at each place.

### What a killed run left may outlive the next run

- The next run clears a folder whose lock is free. Run: when a run was killed within about 8 ms of its start of `curl`, the lock was still held at the start of the next run in 6 of 300 trials, and in none of 180 when it was killed later. The run after that clears the folder.

### The clock and the random numbers are the same in both builds

- Reason: a date, a greeting by the hour or a random example would be told as a change of the branch.
- The clock begins at the start of the run and not at a day in the past, since a page would draw the data of the server as years away, or take a sign-in for run out.
- Cost: what the server writes by its own clock is not reached. It is told as a part that differs at each load.

### A touch screen is no phone

- Reason: a width and a pointer are what a style asks for. The user agent of a phone changes what a server sends, and which phone it is would be one more thing that the request holds.
- Cost: an app that chooses its phone screens by the user agent is compared in those of a desktop. The proposal says so.

### The facts stand in one JSON, and no page is written

- Reason: who is told, and in which words, is known by the agent that starts the tool.
- Reason: the number of a change stands in the JSON and in the names of its cuts, so that a verdict and a page point to the same thing.

### Korean particles are taken off when words are gathered

- Reason: most places of one Korean word carry a particle, and would stand as different words. A particle is taken off only where both words of a pair end in one of the same use, and the texts stay whole.

### Six crates

- Reason: JSON, PNG, zip, the decompression of it and SHA-256 are formats whose reading is not the subject of the tool. The download is left to `curl`, since the crates for HTTPS bring C code to build.

## Measured

On 2026-12-19, with two servers of one build of an app of 659 screens in three looks, on a Mac with 10 cores whose load average stood at 15 to 25 from other work:

| Run | Time | Memory at most | Told |
| --- | --- | --- | --- |
| Nothing changed | 285 s | 1.6 GB | 659 compared, 0 changes |
| A style sheet that widens the letters of each screen | 1,185 s | 3.4 GB | 659 compared, 1,095 changes, 210 differences, 2,190 cuts and 662 pictures of 123 MB |

None of the screens was named as not compared, and none differed at each load. The times were not measured on a quiet computer.

## How it is tested

- The rules of `points.rs`, `elements.rs`, `words.rs`, `request.rs` and `materials.rs` with values, without an engine.
- What an engine shows with pages of the tests, which a small server in the tests gives out on 127.0.0.1.
- `specs/<name>/ties.json` names the test of each scenario.
- The windows, the programs of the Dock and the questions of macOS with a script that lists them, in a test that runs on macOS alone. The script is also given a program that stands in the Dock, so that a list that finds nothing fails.
- `cargo mutants` on the files of rules: a change that no test notices gets a test, or its reason stands here.
- The waits of 60 seconds with a wait that the test sets.
- `cargo mutants` on `points.rs`, `elements.rs`, `words.rs`, `resting.rs`, `request.rs` and `place.rs`, with the unit tests, on 2026-12-19: 360 mutants, and after the tests that the first run asked for, one that no test notices. It replaces `column + 1` with `column * 1` in `runs_that_changed` of `words.rs`, and gives the same runs: where the two words differ, the count of common words from a place is the larger of the two counts that the line compares, so comparing with it chooses as the line does. A run that times out counts as noticed. The other files are tested through the engine, whose tests take a minute, and were not run with mutants.

## Scenario review

One run searched 26 requirements with 79 scenarios, by a reading. It returned 113 clauses, 45 that no scenario shows in whole or in part, and 36 behaviors. The specs were then written anew with 41 requirements and 121 scenarios.

Ended: 2026-12-18T23:05:00Z

Cut:

- Nothing before the search: the delta specs were written new, one behavior a requirement.

Added:

Each of the 45 clauses got a scenario, or the missing things got their names in the scenario that shows the rest. The behaviors that a sentence of the proposal forbids:

| The behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| A value that the server writes anew is told as a change | The proposal: a part that differs at each load is told apart from a change | The requirement "A part that differs at each load is told apart from a change" |
| `crypto.randomUUID()` gives another value at each load | The proposal: the app sees the same random numbers in both builds | "A screen that shows the time and random numbers" |
| A screen that is too high in one look is compared in none | The proposal: it compares each screen in each width | "A screen that is too high in one look" |
| A change of a placeholder or of the value of a field is told without its text | The proposal: each text before and after | "A field" |
| A button that stands out of its card on the left is not told | The proposal: what became wider than its place | "A new button that does not fit" |
| Another background of a card without a text counts for no change | The proposal: each value before and after, with its element | "Colors of an element without a text" |
| A word below the end of the cut has a place outside of it | The proposal: the place of each word that changed | "A word below the end of the cut" |
| A word with a full stop is gathered as another word, and a gathered word names no pages | The proposal: the same word once, with the count and the pages | "Words with a particle and with a sign", "One word in many places" |

Settled in the proposal, the specs and the decisions above, where nothing written had settled them:

- A look with a touch screen stands for no phone.
- A part that only a load in another look draws is missed. A word that comes with a request is waited for.
- A value that cannot be used, an address that is named twice in one scene and a place that cannot be written to are refused before the engine starts.
- An app that does not answer, and a run that could compare no screen, fail.
- A screen that was not compared in one look counts as not compared, and its changes in the others are told.
- Two runs with one `--out` do not clear the folder of each other.
- A download that falls silent ends after 60 seconds.
- Each load starts with the cookies of its scene and empty storage. The engine plays no sound, and reaches another port of the two hosts and nothing else.
- An engine that ends during a run is started anew.
- What moved counts as changed. An element that only moved has no difference, and a title that differs alone is no change.
- A change holds the number of its places, and has the same number at each run of the same builds.
- The clock of the pages begins at the start of the run.
- A screen that is sent on to another address is compared, and told with that address.
- A cut is transparent where its picture does not reach. A new screen that is white is named as not compared. A new address stands there with each scene that it looks the same in.
- The file holds the versions, the time and the origins of its run.

Asked:

- None one by one. The approval of the proposal answers the list above.

Dropped:

- None.

Not searched: what the lists above added, and what the build showed to be missing and was written into the specs after the approval:

- An answer that is no page, such as a file to download, is named as not compared.
- An overflow of one pixel counts as none, and an overflow is told of the innermost element.
- A difference of the layout counts for a part in which it moved something.
