# Design

## Context

- `under_the_pointer` of `src/hover.rs` moves the pointer over an element, waits with `rest` of `src/page/mod.rs` until the page is quiet for 100 ms, takes a picture of the whole page, reads the styles, moves the pointer off, waits again and takes a second whole picture.
- `src/hover/compared.rs` does this for each pair of a comparison in both builds, and compares the points that the two pictures of each build differ in. A pair that differs is hovered again in a further load, and told when it differs there too.
- `src/page/reader.js` reads the elements of a page with their boxes, their texts and the 32 styles of `src/elements.rs`. It does not read `::before` and `::after`.
- The unit `2026-12-20-a-faster-hover` left the pointer, the waits and the pictures as they were, and rejected a forced state of `:hover` because it told 42 of 155 hovers otherwise. That trial forced the state on the element alone, and gave no event. A pointer over an element also puts each ancestor into `:hover` and gives the events that scripts listen for.
- The level of design that this change touches is the code. The domains read are CSS of the harness, with its file on content shown on hover, and headless Chrome.

## Decisions

### A hover is a state and events, not a move of the pointer

- The tool sets `:hover` on the element that the middle of the box shows and on each ancestor, with the call of the engine that forces a pseudo-class, and dispatches the events of a mouse that comes, with the pointer type `mouse`, on that element.
- Reason: what a style sheet shows under `:hover` follows from that state alone, and the engine gives it in the next frame. With the state on the ancestors and the events, 40 of 42 kinds of one page gave the bytes of the cut under the pointer; the state on the element alone gave 31, and the state on the ancestors without events 33.
- The element is the one that the middle shows, as the pointer would meet it. Reason: a part of an element that answers the pointer by a rule of its own is hovered as now.
- `pointerenter`, `mouseenter` and the two events of leaving that do not bubble are given to each ancestor too. Reason: a mouse that comes from outside the page enters each ancestor, and a script that listens on a row for `mouseenter` hears nothing when the event goes to the innermost element alone.
- Rejected: moving the pointer for the elements that a script answers. No reading of the page tells which they are, since a library can listen at the root of the page.
- Rejected: events without the forced state, which show no rule of a style sheet.

### Nothing is waited for but a frame and the requests of the hover

- After the hover the animations are put at their end, one frame passes, and the requests that began since are waited for, for 5 seconds at most.
- Reason: a rule of a style sheet answers in that frame, and a transition is at its end. The wait of 100 ms twice a hover was 205 ms of the 426 ms that a hover takes.
- One frame passes after the last request, and the animations are put at their end once more before it. Reason: a script that writes an answer into the page does so after the request ended, and a script that begins an animation in the frame after the events, such as the exit of a tip that is removed when its animation ends, otherwise leaves that element in the page.
- The engine draws its frames without the limit of 60 a second. Reason: with the limit, the picture under the pointer came 60 to 70 ms after the events, and without it 20 to 30 ms. The scenario of a timer first named 50 ms, and its picture came after that timer on Linux even without the limit; it names one second, which no frame and no picture of a page reaches.
- The same is waited after a hover ended. Reason: a color that goes with a transition is otherwise read on its way, and the page is taken for one that did not come back.
- Kept: the wait for a request, which costs nothing where no request begins, and without which a picture that a hover loads is missing.
- Given up: a script that draws after a timer. The wait until the page rests caught one that drew within 100 ms and none later.

### What a hover changes is read, and drawn only where the builds differ

- In the load that hovers the pairs, the tool reads each page under the hover and holds the reading against the reading at rest. Pairs whose readings change the same are done. For a pair that changes otherwise, the pictures under the pointer are taken in that same load, while the state is set, and the pair goes on as now: points, the rule of a changed part, the further load, the places that differ at each load.
- Reason: on one page of 3,838 elements the reading took 42 ms against two whole pictures of 224 ms, and gave the verdict of the pictures for 147 of 151 kinds. A change between two builds touches few hovers; the others are the same by their values.
- The pictures of the differing pairs are taken in that load. Reason: the further load and the places that differ at each load then work on pictures of two loads, as they do now, and each app is asked as often as now.
- The reading holds the 32 styles that the materials tell, eight more that paint and that a hover often sets (`outline`, `text-decoration`, `text-shadow`, `fill`, `stroke`, `filter`, `backdrop-filter`, `clip-path`), the boxes, the texts, `::before` and `::after`, and what a `canvas` shows. Reason: every computed property took 1,259 ms a reading and found nothing more on the page of the trial; a layer of a style sheet is drawn by `::before` or `::after`; a chart draws on a `canvas`.
- Boxes are counted from the hovered element. Reason: a link that stands lower in one build changes the same under the pointer in both.
- Rejected: telling a change from the readings alone, without pictures. The materials give cuts, and the rule of a changed part is a rule of points.
- Rejected: reading only the elements that a rule with `:hover` names. A script changes others.

### The page that came back is read

- After a hover ends, the page is read again and held against the reading at rest, in place of the second picture.
- Reason: the picture was 16,384 points high where a part of the page is as high as the window, and served this question alone.

### `hovers` and a hover without a pair keep their pictures

- They hover as this design says and take the picture at rest and the one under the pointer of each kind.
- Reason: their cuts and whether the pointer changes any point are what they give.

## Risks

- A difference between the builds that shows under the pointer in none of the values that are read is not told. The reading and the pictures disagreed on 4 of 151 kinds of the trial, 1 that the pictures alone showed and 3 that the reading alone showed; the four were not looked at. The build holds the changes that this tool tells against those of the tool at the base of the unit, on the screens of an app, and names each that differs.
- A script that asks whether an event is trusted does not answer.
- The trial drove the engine with another client than the tool. The time of the tool is measured when it is built.

## How it is tested

- Each scenario of the delta has a test that draws pages written for it.
- The scenarios that the specs hold stay and pass.
- The two tests of a layer that a script draws in the next frame and after a timer take a lock on a file of the build alone, and each other run of the tests takes it shared. Reason: while other tests drew, the picture under the pointer came after the timer.
- The mutants of the lines that this change touches, with all the tests but the one that reads the commit from git: 31 caught, 3 that ran past the limit of their time, 30 that do not build, none missed.
- The measures: the requests of the unit `2026-12-20-a-faster-hover`, run twice with the tool built from this change and twice with the tool built from `develop`, on one machine of 10 cores. Each change, hover and element not hovered that the tools tell was held against the other by its screen, its look and its element, with the bytes of the cut of each hover.

| Request | `develop` | This change |
| --- | --- | --- |
| `hovers`, 46 screens, 155 hovers and elements not hovered | 30.1 s, 29.8 s | 20.6 s, 20.5 s |
| `compare` with the hover, 46 screens | 109.4 s, 109.6 s | 74.0 s, 73.9 s |
| `compare` without the hover | 23.2 s, 23.0 s | 23.5 s, 23.5 s |

- What the tools tell: after the change, the same in each run of each request, and the cut of each hover the same bytes. Before the last frame of a hover ended the animations again, 11 elements of 4 screens in each of `hovers` and `compare` with the hover were told otherwise: a tip of the page stayed after the hover with `opacity: 0`, since its exit animation began in the frame after the events and the page removed it when that animation ended. The next kinds were named `page changed`, and their hovers and the changes under the pointer were missing.

## Scenario review

Searched: 6 requirements with 37 scenarios. The run returned 47 clauses, 13 of them not shown or shown in part, and 4 behaviors.

Ended: 2026-12-20T11:52:57Z

Cut:

- Requirement "The pointer is moved over each kind of element that can be pressed": split. Which elements are hovered stays; how an element is hovered went to the new requirement "An element is hovered without the pointer of the engine" with its four scenarios. Reason: two behaviors.
- Requirement "What the pointer changes is compared between the two builds": split. The reading of a page and the rule that a hover which changes the same takes no picture went to the new requirement "A hover is drawn only when it changes otherwise in one build" with its eight scenarios. Reason: two behaviors.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The same value of each style makes one kind; only the color was named | | Scenario "Each style that makes another kind" |
| Requests are waited for that began since the hover | | Scenario "A request that began before the hover" |
| Nothing else is waited for; shown for a timer alone | | Scenarios "A layer that a timer draws" and "A request that began before the hover"; no scenario names fonts |
| The waits come before the page is read | | Scenario "Two pictures of other heights that the pointer loads" |
| The page is read when a request ended, before a script wrote its answer | "and then for one more frame" | Scenario "A list that a script writes from an answer" |
| The pointer is moved over none of the elements named `page changed` | | Scenario "The kinds after a menu that stays" |
| After a hover ended the page is read while a transition runs, and the next kind is named `page changed` | "it SHALL wait in the same way after it ended a hover" | Scenario "A color that goes over 300 ms" |
| The pointer is moved over the first pair of each kind | | Scenario "Two pairs of one kind" |
| The hovered element itself is put into the state of `:hover`, and the state is taken away | | Scenario "A link with a rule of its own" |
| Each event of a mouse that comes, at the middle | | Scenario "Each event of a mouse that comes" |
| Each event of a mouse that leaves | | Scenario "Each event of a mouse that leaves" |
| `pointerenter` and `mouseenter` reach the innermost element alone, and a listener on an ancestor hears nothing | "to each of those ancestors from the outermost on and then to that element" | Scenario "A menu that the row of a link opens" |
| `::after` is read | | Scenario "A layer of a style sheet whose corner differs", which now names both |
| An element that the reading at rest alone holds | | Scenario "A mark that goes under the pointer in one build alone" |
| The pictures of a pair that differs are taken later, from a page that another hover changed | "while the element is hovered, before the hover of another element" | Scenario "A hover that differs before a menu that stays" |

Asked: none

Dropped:

- "`::before` and `::after` where they hold content": the words "where they hold content" were taken out of the requirement. A pseudo-element without content has no box and no value that differs.

Not searched: the thirteen scenarios and the four sentences that this review added.
