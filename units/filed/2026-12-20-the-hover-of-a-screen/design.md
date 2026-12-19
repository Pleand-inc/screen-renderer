# Design

## Context

- The tool draws a screen at rest and sends the engine no message of a pointer: `src` holds no `Input.*` message (read in the code).
- A page of the first load stays open through the looks, and `Camera::dress`, `rest`, `picture` and `elements` take a page and can be called again. `Opened` holds one picture, the names of the pictures hold the screen, the look and the build, and each call of `elements()` of `reader.js` empties the list that `places()` reads (read in the code).
- A change is found by its look and the points that differ, and the materials name a screen by its address and its scene. No field holds a state (read in the code).
- Run with the engine of the tool, 159.0.8154.112 on macOS on arm64, through its debugging port: after `Input.dispatchMouseEvent` of the kind `mouseMoved` over a link, the style of `:hover` held and the next `Page.captureScreenshot` showed it, and after a move away it was gone.

## Goals / Non-Goals

Goals:

- A change that shows under the pointer alone is told by a comparison.
- One build can be read at rest and under the pointer without a script of the caller.
- Both uses are one way of drawing a screen under the pointer.
- The request names no element of an app.

Non-Goals:

- A press, a key, a scroll, the focus, or a state that the app reaches after one of them.
- A hover on a touch screen.

## The parts

| Part | What it does |
| --- | --- |
| `request.rs` | `hover` of a screen of `compare`, and the request of `hovers` as a type of its own |
| `main.rs`, `lib.rs` | The call `hovers`, from its request to its folder |
| `page/reader.js` | Which elements can be pressed, with the kind of each, and whether the middle of one is covered |
| `page/mod.rs`, `page/questions.rs` | The pointer moved to a place and away from the page |
| `hover.rs` | One screen under the pointer: the kinds, the pictures, what the pointer changes, and the second load |
| `screen.rs` | Starts the hovers of a screen after its comparison at rest |
| `materials/` | The state of a change, the element under the pointer, `hovers` and `notHovered` |

## Decisions

### A hover is a state of a screen, drawn in one way for both calls

- `hover.rs` draws one page under the pointer: it reads the elements that can be pressed, moves the pointer over one of each kind and takes the pictures. `compare` runs it on a page of each build and compares the results; `hovers` runs it on one page and writes the results.
- Reason: a comparison that misses hovers and a review that has no tool are one lack, that the tool draws one state. Two ways of drawing would differ in what they hover.
- Rejected: the comparison alone, which leaves the review of one build to scripts; the call for one build alone, which leaves the comparison blind; `compare` with one origin left out, since a comparison of one build compares nothing and the request would name a build it does not use.

### The tool finds the elements, and the request says only which screens

- The list of what can be pressed is fixed in the tool: tags, roles, `tabindex` and the pointer of a hand. A request cannot add to it or take from it.
- Reason: an element with a fault under the pointer is one that nobody thought to name, and a list of names in a request is of one app and goes stale.
- `hover` is a part of a screen, not of the request, so that a caller with hundreds of screens can ask for one scene of an address.
- Cost: an element that answers the pointer and is none of the list, such as a `div` with a style of `:hover` and the usual pointer, is not hovered.

### One element of a kind

- A kind is the tag, the styles that the tool reads and the width and the height of the box at rest. The first of a kind in the order of the page is hovered.
- Reason: four screens of one app held 11 to 35 elements that can be pressed and 8 to 13 kinds (measured with another browser), and a move with a whole picture cost 81 to 95 ms. Each element of 659 screens in three looks would be some 50,000 moves a build.
- Cost: an element whose answer differs from the first of its kind only by where it stands, such as the last row of a box with round corners, is missed. The class of an element is not part of a kind, since the tool reads no class.
- Rejected: one of a kind over all screens. The same kind in another box can answer in another way, and screens are drawn in lanes that share nothing.

### The hovers of a screen have a load of their own

- For a screen with `hover`, `compare` opens a page of each build after the comparison at rest, in the first look without a touch screen, and dresses it for each further such look. `hovers` does the same with one page.
- Reason: the pictures at rest of all looks come from one page, and a pointer left over an element would stand in the picture of the next look. The elements of both builds are paired before a kind is chosen, which needs both pages open at once, as the second load at rest has them.
- The pointer is moved out of the page before the picture at rest of each look of that load.
- Each page of the tool, of every load, is opened in a window whose corner stands 200 pixels right of and below the corner of the screen. Reason: on Linux the engine moves the pointer to the corner of the screen after a page loads, before the tool sends a move. With the window at the corner of the screen, the first element at the top left took that move in each load: a `mouseenter` and the style of `:hover` stood in the pictures at rest of the comparison. With the window away from it, the move falls outside the page. On macOS the engine makes no such move.
- Cost: a screen with `hover` costs one more load a build, and a second one where a hover differs.

### What the pointer changes is read against the picture at rest of the same page

- The points of a hover are those that differ between the picture under the pointer and the picture at rest of the same page in the same look. Two builds differ under the pointer when those points, or what stands at them, differ by the rule of a changed part.
- Reason: a part that differs at each load, or that changed at rest, is the same in both pictures of one page and falls out. A change at rest is told once, at rest.
- A hover that differs is told after the pages were loaded again and the same elements hovered again, as a difference at rest is told after a second load. A hover that differs between the two loads of one build is told in `differsAtEachLoad`.
- On that further load a pair is dropped without a word when the page did not come back to rest before its turn, or when the pair is no longer the first of its kinds. Reason: nothing was confirmed of it, and the first load already named what it could not hover.
- A screen whose picture at rest is of one color or higher than the look has no hover in that look and is not named again. Reason: the comparison at rest names it in `notCompared`.
- A change with the state `hover` holds no differences and no texts. Reason: those are read from the page at rest.

### Each hover starts from the page at rest

- After the picture under the pointer, the pointer is moved off the page and a picture is taken. When it differs from the picture at rest, the first element of each kind of that page that is left is named in `notHovered` with the reason `page changed`: those are the elements that the pointer would have been moved over.
- Reason: what a hover leaves behind would stand in the picture of each later hover and be told as theirs.
- A page that a hover left changed is closed, and the next look gets a new page.
- Cost: two pictures for each hover.

### What the pointer changes is counted from the corner of the element

- The points of a hover are kept as places from the upper left corner of the element. Two builds, two screens and two hovers are compared by those places.
- Reason: an element that a change at rest moved answers the pointer as before, and the same answer of one element on many screens is one thing to tell.
- The cuts of a change under the pointer are cut in both builds at the box of the element of the build after. Reason: the two cuts are read side by side.

### A pair is of the kind of both its elements

- Two pairs are of one kind when their elements are of one kind before and of one kind after. A pair whose element left its kind in the build after is hovered by itself.
- Reason: the element that a change made different from its neighbors is the one whose hover may have changed.
- An element of the build after whose pair in the build before cannot be pressed is an element without a pair.

### An element whose middle is covered is named, not hovered

- Before a move, the page is asked which element shows at the middle of the box. When it is not the element or inside it, the element is named in `notHovered` with the reason `covered`.
- Reason: the pointer would stand over the other element, and the picture would be told as the hover of the first.
- In a comparison a pair with one covered element is hovered in neither build, and `notHovered` names the build.

### A change holds its state, and hovers without a pair stand in a part of their own

- `state` of a change is `rest` or `hover`, and a change is found by its state, its look and its points. A change at rest written by a version without this part holds no `state`; a reader takes a change without it as one at rest.
- `hovers` holds what is drawn and compared with nothing: every kind for the call `hovers`, and for `compare` one of each kind of the elements of the build after without a pair and of a screen that stands in the build after alone. The pictures of a hover are named with the number of the hover and the state.
- Reason: a reader of a change expects a before and an after of two builds. A hover of one build has a rest and a pointer of one build, which is another pair.

### An element that was not hovered is told once

- Elements that were not hovered are one when their look, their reason, their build, their tag, their text and the size of their box are the same. The one holds the count of its screens, its pages, and one screen with the place of the element on it.
- Reason: on an app of 659 screens a row for each screen gave 14,926 rows, 3.5 MB of a file that is 184 KB at rest, and 377 of them differ in those parts. The same element stands on most screens, such as a hidden control of a form or a card that a scrolling box cuts.
- Rejected: a row a screen, which a reader cannot read through; the kind of the element as the key, since the kind holds styles that the reader of `notHovered` is not given.

### The request of hovers is a type of its own

- It holds `app`, `looks`, `scenes` and `screens`, each screen with `address` and `scene`. It refuses the parts of the request of `compare` that it does not know, as each request refuses an unknown part.
- Reason: `before`, `after` and where a screen stands say nothing of one build.

## Risks / Trade-offs

- A run with hovers takes several times as long as one at rest. On an app of 659 screens in three looks, two of them without a touch screen, served by two development servers on one Mac, a comparison at rest took 567 s and the same comparison with `hover` on every screen took 4,304 s. Of its 144 changes 62 were under the pointer. A caller chooses the screens that get `hover`.
- What appears under the pointer after a delay of the app is drawn only when it is there at rest.
- The purpose of the spec `pictures` says that a picture shows a screen at rest. A delta holds requirements alone, so the sentence is changed by hand in the commit that files the unit.

## How it is tested

- The tests of the engine get pages with styles of `:hover`, served as the pages of the tests at rest are.
- What can be pressed, the kinds and what is covered are read by the script of the page, and tested through a page of the engine.
- Two mutants stay. `||` to `&&` where a further load is asked for (`src/hover/compared.rs`) shows only with a page that stays changed on the third load alone, and no test builds one. The guard of `--version` (`src/main.rs`) is held by a test that reads the commit from git, which the copy of the mutation run does not have.
- The place of the window (`src/page/mod.rs`) is held by the tests of hovers on Linux alone, in the check of a pull request: on macOS the engine makes no move of its own, and a mutant of the place stays there.
- Five more stay in code that the fold of `notHovered` reads and did not change. `-` to `/` in two orders of sorting (`src/materials/mod.rs`) leaves the order as it is. In `src/screen.rs`, `>` to `>=` dresses the first look once more with the same result, the page that is not closed costs the engine memory alone, and `+` to `-` cuts the first pause of the wait for rest, which only a test of timing would show.

## Scenario review

One run searched 11 requirements with 32 scenarios, and returned 57 clauses, 28 clauses not shown and 12 behaviors.

A second run searched the requirement "The materials name the elements that were not hovered" alone, after it was reworded so that the same element is told once, and returned 7 clauses, 2 clauses not shown and 2 behaviors.

Ended: 2026-12-19T14:34:27Z

Ended: 2026-12-19T20:43:21Z

Cut:

- Reworded "The materials name the elements that were not hovered" before the second run: elements that are the same in look, reason, build, tag, text and size are one, since a run on 659 screens gave 14,926 rows. Written: "One covered link on two screens", "Two covered links with another text", "One link in two looks, for two reasons and with two sizes". Reworded: "An element that was not hovered" names the screens and the page.
- Split "The call hovers draws the hovers of one build": its refusals became "A request of hovers that cannot be used is refused", since drawing and refusing are two behaviors.
- Split "A picture under the pointer is taken when the page rests again": the covered element became "An element whose middle is covered is not hovered", since they are two behaviors and the clause "not inside it" had no scenario.
- Split "The materials hold the hovers that are compared with nothing": `notHovered` became "The materials name the elements that were not hovered", since they are two parts of the file.
- Reworded the THEN of "One link in two looks, for two reasons and with two sizes" after the build: it counts six elements, since each of the three screens is drawn in both looks.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| `"hover": false` written out, compared at rest alone and loaded as often | | "A screen that asks and two that do not" |
| The looks, the scenes and the screens of the request of `hovers`; the look with a touch screen that is not drawn; `pictures/` | | "One build with a link" |
| The output, the processes and the folder of a run of `hovers` | | "How a run of hovers ends" |
| Each fault for which `compare` refuses a request; the parts of a screen of `compare` | | "Each fault that compare refuses", "Each part of a request of compare" |
| An `a` without `href`, a `tabindex` below 0, a child of an element with the pointer `pointer` | | "Each element that can be pressed" |
| A kind by its tag, a style and its height; of one screen in one look | | "What makes another kind", "A kind is of one screen in one look" |
| The middle of the element | | "Where the pointer stands" |
| The rest after a move, with a request that the pointer opens and an animation without end | | "A picture that the pointer loads", "An animation without end under the pointer" |
| The pointer is not moved to a covered element | | "A link under a layer" reads that no picture shows the layer under the pointer |
| One more load, the pairing, the kind of a pair, the rule of a changed part | | "The loads of a screen whose hovers do not differ", "Two links whose texts are swapped", "A pair that leaves its kind in the build after", "A difference too small to be seen" |
| The load when a hover differs, the elements hovered again, and where the told comes from | | "The loads of a screen with one hover that differs" |
| The cut before and the whole pictures of a change under the pointer | | "A change under the pointer" |
| The hovers of `compare`; the number, the look, the pages, the element and the whole pictures of a hover | | "A button that the build after adds", "A link that changes its color" |
| The hovers of a screen that stands in the build after alone are not drawn | The command draws the hovers of that build and compares them with nothing | "A screen in the build after alone" |
| A screen of `hovers` that cannot be drawn is drawn as any other | It is named as `compare` names one that cannot be compared | "A screen that answers with 500" |
| A menu that a hover leaves stands in the pictures of the later hovers | "Each hover starts from the page at rest" | "A menu that stays" |
| A link covered in one build alone is told or held | A pair with one covered element is hovered in neither build | "A link covered in the build before alone", "An element covered in one build" |
| A link that a change at rest moved is told as a change under the pointer | The points are counted from the corner of the element | "A link that a longer text moved" |
| A pair whose kind differs between the builds is hovered in neither | A pair is of the kind of both its elements | "A pair that leaves its kind in the build after" |
| A number under the pointer that differs at each load is told as a change | It is told among the places that differ at each load | "A number under the pointer that the server writes anew" |
| One change under the pointer of two screens holds one place alone, or is two changes | Changes under the pointer are one by their look and their points from the corner of the element | "One link at two places" |
| Three alike buttons without a pair are three hovers | The first of each kind is drawn | "Three buttons that the build after adds" |
| The same link that answers in two colors on two screens is one hover | Hovers are one by their look, their kind and their points | "One kind on two screens" |
| An element not hovered in a comparison names no build | `notHovered` holds the build for `compare` | "An element covered in one build" |
| What a page of an element that was not hovered holds | | "One covered link on two screens", "One link covered in another build on a second screen" |
| Elements that differ in their build, their tag or their height are kept apart | | "Covered elements with another tag or another height", "One link covered in another build on a second screen" |
| Two covered links of one screen that differ in a style alone are told as one, and the place of one is held | "on one screen as on several, and a screen that holds several of them is counted once"; allowed by the decision "An element that was not hovered is told once" | "Two covered links of one screen that differ in their color alone" |
| After a hover that leaves the page changed, the other elements of a kind that was hovered, or each element of a kind that was not, are named | "the first element of each kind ... No other element of a kind is named", since the pointer is moved over one element of a kind | "A menu that stays" |

Asked:

- none. The behaviors that nothing written answered were decided by the session, which was given the choice of what the hovers are for, and stand under Decisions.

Dropped:

- Two links that look alike at rest and answer the pointer in two ways are one kind: the requirement now says "whatever they show under the pointer", the scenario "Two links that differ under the pointer alone" shows it, and the proposal names it among what is missed.

Not searched: the requirement "Each hover starts from the page at rest", and each sentence and scenario that this review added.
