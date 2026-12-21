# Design

## Context

- `rest` of `src/page/mod.rs` waits until `src/page/reader.js` saw no change for 100 ms, the fonts are loaded and no request is open, 5 seconds at most. `at_rest` of `src/screen.rs` takes pictures 250 ms apart at the second load until three in a row are the same, twelve at most.
- After a hover and after its end, `settled` of `src/page/mod.rs` waits one frame, the requests that began since, and one more frame.
- `picture` takes the window, which is as high as the look. A screen is too high when a box that is higher than half the window scrolls.
- A screen that asks for its hovers is loaded once more in each build for them, also when the second load of a look opened the same pages a moment before.
- `src/lib.rs` compares four screens at once at most.
- The engine is started with `--disable-frame-rate-limit`, which the unit `2026-12-20-a-hover-without-the-pointer` added for the frame after a hover.
- The levels of design that this change touches are the code and the architecture, for the time of a page as a part of the engine that the tool now rests on. The domain read is headless Chrome of the harness, with its file on pictures.

The measures of this design were made on 2026-12-21 on one machine of 10 cores with a copy of the tool, on 1,023 screens of two apps in three looks, each with `"hover": true`, where one change shows on every screen, and on a sample of each eighth screen, 129 in all.

## Decisions

### The engine tells the rest of a page

- The tool sets the policy of virtual time of the engine on each page before it navigates. It grants 5,000 ms after a load and after each change of the look or of the height, with the policy that stops the time while a request is open, and waits for the event that tells the end of the grant.
- Reason: a page cannot be seen to rest from outside without waiting, and the engine knows when the timers of a span have run. A span of time of the page costs as much of the clock of the machine as its tasks take. With it the wait for rest, 17% of the time of the lanes, and the waits between pictures, 9%, went, and two runs gave the same bytes in each picture and each cut of the sample.
- The word of the engine alone is not enough, so rounds follow: one frame and 1,000 ms more, until a round changes no element, ten at most. Reason: while the time is held, the page draws no frame by itself, and what a script draws frame by frame stays empty. Without rounds four screens of the sample were white, and two runs differed in 87 and in 162 files.
- Each round puts the animations at their end first. Reason: a script that takes an element out of the page when its exit animation ended otherwise leaves it there, and the kinds after it were named `page changed` on 19 screens of the sample.
- A round is judged by the elements that changed, which the page tells through a `MutationObserver`. Reason: it costs no reading of the page and no picture. Given up: a `canvas` that a script fills over several frames changes no element, and gets one round.
- 5 seconds of the clock of the machine stay the limit. Reason: the time of a page stands still while a request is open, and a request that never ends would hold it without end.
- The grant after a load is 5,000 ms. Reason: it is the span that the tool waits for a page that does not rest now, and smaller grants gave no shorter run on the sample.
- The frame of a round resolves in the frame itself and not in a timer after it. Reason: while the time of the page is held, a timer of 0 ms never runs.
- Rejected: asking the engine for each frame with `HeadlessExperimental.beginFrame`. The engine refuses it on macOS.
- Rejected: `Animation.setPlaybackRate`. It speeds animations and no timer, and the tool already puts animations at their end.
- Rejected: the events of the life of a page. They tell the load and the quiet of the network, and not that the page is drawn.
- Rejected: two pictures in a row, 100 ms apart, in place of three. It shortens the wait and keeps it: the run took 577 s that way against 563 s, and two runs still differ.

### The second load takes one picture

- The second and the third load take their picture when the page rests, as the first does.
- Reason: the series of pictures was the way to see the rest by watching, and the rest is told now. The series was a part of the second load, which took 42% of the time of the lanes.

### A hover gets time of the page, and requests are waited for by the tool

- After the events of a hover the page gets 1,000 ms with the policy that does not stop for requests, then the tool waits for the requests that began since the hover, as now, and makes rounds with that wait in each.
- Reason for 1,000 ms: a tip that a timer opens after a delay shows, which the frame after the events did not reach. Smaller grants gave no shorter run on the sample.
- Reason for the policy: with the policy that stops for requests, a request that the page holds open from before the hover held the time at each hover until the limit of 5 seconds; the scenario of such a request took 15.5 s in the copy. The tool already knows which requests began since the hover.
- Not measured: the copy used the stopping policy for hovers. The time and the verdicts of this decision are measured when it is built.
- What a page changes by itself during that time counts as what the hover changed. Reason: the tool cannot tell a tip that a timer opens from a banner that a timer turns, and a time of the page that stood still during hovers would show no tip that opens after a delay. On the screens of the trial the elements named as not hovered were on 14,658 screens against 14,619.

### A look can grow to the height of its content

- The request names the step with `grows`, and the height of such a look is where the window starts. Reason: a look whose height is a promise, such as one of 900 pixels for a box as high as the window, stays as it is, and the caller chooses.
- The tool measures the foot of each text and of each element without child elements, makes the window higher by whole steps until none ends below it and no box scrolls in it, and rests anew after each change. Reason for the feet: a box as high as the window that hides what overflows scrolls nothing, and the first trial, which grew by the boxes that scroll, missed content at 360 pixels. Reason for the boxes that scroll: content that ends above the foot of the window can still end below the foot of its box.
- What ends as far below the window after a step as before is left out. Reason: a sheet that waits under the foot of the window goes with it, and the window would grow to its limit.
- Whole steps, and not the exact height. Reason: with exact heights 2 screens of the sample were told otherwise, and each height of a picture makes a change of the background a change of its own; with steps of 512 pixels the verdicts of the sample were those of the tool as it is.
- Both builds are drawn at the higher of their two heights. Reason: where a list gets longer, what stands at the foot of the window would otherwise stand at two places and be told as changed.
- A later load of a screen in a look opens at the height that the load before found. Reason: most loads of a comparison in which screens differ are second loads, and each would grow again through the same steps. Given up: a page that reads the height of its window as it loads sees another height at its second load.
- A text counts where the page displays it, also where a box cuts it off. Reason: the tool cannot tell a box that cuts a list off at the foot of the window from a panel that is closed, and a window that is higher than needed loses nothing.
- The height stays during the hovers. Reason: what a hover changes is held against the picture at rest of the same page.
- Rejected: taking the part of a high window that holds content. What stands at the foot of the window reached 16,369 pixels on every picture of one app, and the run was no shorter.
- Rejected: a lower fixed height. At 4,096 pixels one screen of the sample was too high, and at 2,048 pixels 44 of 83.
- The heights that the screens of the trial need are 1,010 pixels at the median and 2,856 at most in one app, and 150 and 5,118 in the other. Pictures were 37% of the time of the lanes at 16,384 pixels and 9 to 13% with the fitted heights.

### The hovers of a look use the pages of its second load

- Where a look got a second load, its pages stay open for the hovers of that look, and the pictures of that load are the pictures at rest.
- Reason: the load for the hovers opened the same address in the same look again. The loads of a screen went from 9.3 to 7.3 on the sample, and the verdicts stayed.
- A look without a second load gets the load of the hovers as now.

### As many screens at once as cores

- Reason: with four screens at once 7 of 10 cores were busy. With the other decisions of this design, ten took 635 s where eight took 678 s.
- Before these decisions more lanes gained little, 2,140 s against 2,462 s, because each picture was 16,384 pixels high.

### The limit of the frame rate comes back

- Reason: with the time of a page held and no limit, a picture took 3 to 10 seconds on some pages, and 50 ms with the limit. The frame after a hover, for which the limit was taken away, is now a step of a round.

### The reads of a document are made in one world

- The tool makes the world in which its script reads a page once for a document, and makes it anew when the engine tells that the page shows another document.
- Reason: a world was made for each read, 34,000 times on the sample of the first app, which took 36 s of the 745 s that its lanes spent.

### A part that is not drawn is told before its values are read

- The reading of the elements at rest and under a hover asks whether `::before` and `::after` of an element are drawn before it reads their values.
- Reason: the values of a part that is not drawn were read and dropped. The reading of a page took 18 ms and takes 7 ms, and a hover is read twice.

## Risks

- Virtual time is marked experimental in the protocol. The version of the engine is the one that the tool names, so a change of it comes with a change of that version, and the tests of the scenarios meet it.
- The whole run takes 632.6 s on the machine of the trial, 33 s more than the 600 s that the caller of the trial asks for, where the copy of the trial took 593 s. Of the time of the lanes on the sample of the first app, 42% is the loads, 31% the hovers and 9% the pictures.
- A page that draws on a `canvas` over frames, plays a video, or writes after a round without a change is drawn earlier than it rests.
- The changes of one background are more: 133 against 61 on the screens of the trial. The sums of the screens under them are 1,065, 1,065 and 286 in the three looks against 1,065, 1,058 and 315; a verdict for each screen is at hand for the sample alone, where it is the same.

## How it is tested

- Each scenario of the deltas has a test that draws pages written for it.
- The scenarios that the specs hold stay and pass. The page of the scenario "A picture that is late" was late by a loop on the clock of the page, which does not go on inside a task while the time is held; it is now late by a request that holds the script and is answered after 5.5 s.
- With the limit of the frame rate back, a page whose time was held while another page of the engine loaded gave no picture. The engine is started with `--run-all-compositor-stages-before-draw`, with which it gives one. On the sample with `--disable-frame-rate-limit` in its place, more than 10 pages gave no picture and the run stopped.
- The clock of a page is the instant at which the run began and the whole milliseconds since the load, so that two runs read the same number.
- The limit of 5 s is counted from the grant at the load or at the change, and a grant ends no earlier than 250 ms after it was made.
- Mutation of the lines that this change touches, with all the tests but the one that reads the commit from git, and a limit of 150 s a mutant: 75 caught, 63 that do not build, 4 past the limit, none missed. The four stop the grant or the holding of the time, and the tests then wait past the limit. Of the lines of the two decisions on the reads, run after them: 11 caught, 2 that do not build, none missed.
- The comparison of the trial, on one machine of 10 cores with nothing else running, with the change that every screen shows: 129 screens in three looks, with the tool built from this change before the two decisions on the reads, whose request names the height 768 and `"grows": 512` for each look, and with the tool at the base of the unit, whose request names 16,384. Each wrote a line for each screen and look with its verdict.

  | Run | Screens | Tool at the base | This change | Second run of this change |
  | --- | --- | --- | --- | --- |
  | First app | 83 | 299.0 s | 72.3 s | 74.1 s |
  | Second app | 46 | 106.2 s | 17.3 s | 17.4 s |

- Of the 387 lines of a screen and a look, the two tools tell 385 alike. Of the other two, one a verdict at rest and one the elements that a panel covers, the tool at the base tells each as this change does when the screen is run alone; its run of the sample told them otherwise.
- The two runs of this change tell each line alike, and each picture and each cut is the same file. The materials of the first app differ in one style: the margin of a list inside a closed menu, which no picture shows, is read as 0 or as 319 pixels in other screens from run to run. Six of those screens alone, three runs each, read no difference. Why the reading changes was not found.
- The whole run of 1,023 screens through the caller, with the use of the processor sampled beside it, once with a world for each read and the values of each part read, and once with the tool of this change:

  | Step | A world for each read, each part read | This change |
  | --- | --- | --- |
  | Builds and servers | 12.4 s | 15.0 s |
  | Walk of the screens | 3.8 s | 5.9 s |
  | Tool, first app, 659 screens | 574.1 s | 516.5 s |
  | Tool, second app, 364 screens | 103.0 s | 94.9 s |
  | Whole | 693.6 s | 632.6 s |

- Each picture and each cut of the two runs is the same file, 434 of the first app and 1,488 of the second. An earlier run of the first of the two took 794.1 s; what else ran on the machine then was not looked at.
- The whole run tells what the run at the base tells but the number of changes in the first app: 124 against 61 (34, 47 and 43 in the three looks against 18, 20 and 23), as the trial found. In both, every screen is compared, no change is a hover, 375 and 49 entries are not hovered, and the second app has 372 changes.
- The time of the lanes on the sample of the first app, 566 s for 83 screens with the tool of this change: 239 s for 542 loads (a new page 49 s, the answer of the app 45 s, the load 145 s), 178 s for 2,298 hovers (the frames of the rounds 48 s, the readings 33 s, the forced states 29 s), 50 s for 874 pictures. Without hovers the sample took 54.7 s where it took 80.6 s with them, before the two decisions on the reads.

## Scenario review

Searched: 11 requirements with 61 scenarios. The run returned 51 clauses, 18 of them not shown or shown in part, and 7 behaviors.

Ended: 2026-12-21T00:31:00Z

Cut:

- Requirement "The time of a page passes as the tool grants it": split. The rounds went to the new requirement "Rounds are made until one changes no element" with five scenarios; "A timer of three seconds" stays. Reason: two behaviors.
- Requirement "A look that grows is drawn as high as its content": split. That the height stays from the picture at rest to the last hover went to the new requirement "The height of a page stays while it is hovered" with the scenario "A menu under the pointer that ends below the window". Reason: two behaviors.
- Requirement "What the pointer changes is compared between the two builds": not split, though it states on which pages a look is hovered and how pairs are compared. Reason: the main spec holds its scenarios of the loads under it, and a modified requirement keeps them under their names.
- Scenario "Two pictures that agree before the screen changes" of "A difference is told only when a second load shows it": reworded under its name. Reason: the series of pictures that it showed goes; it now shows a screen that looks at rest early and changes later.
- Scenario "A layer that a timer draws" of "What a hover shows is taken at the end of each animation": reworded under its name, half a second and the layer shows. Reason: the hover gets 1,000 ms of the time of the page.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| A look has a width | | Scenario "The width of a look" |
| A screen says whether it stands in the build before | | Scenario "A screen in the build before alone" |
| A request with a value that cannot be used writes nothing | | Scenario "Each value that cannot be used", which now names the folder |
| The time is held from before the load and passes only by a grant | | Scenario "A clock between two timers" |
| The screen is not higher than the window; shown for a box as high as the window alone | | Scenario "A page that is higher than the window" |
| No element without child elements ends below the window | | Scenario "A picture below the window" |
| The page rests anew before it is measured | | Scenario "A list that gets longer after the height changed" |
| The height that the builds need at that load | | Scenario "A list that is longer at the second load" |
| The rest after a change of the height | | Scenario "A screen that takes another word after its height changed" |
| The limit of 5 seconds after a change | | Scenario "A request that stays open at the second look" |
| The second load is in that look alone | | Scenario "A menu that a load at 1440 alone draws" |
| Each animation is put at its end after the hover; each named one ended within the grants | | Scenario "A color that changes over ten seconds" |
| The same is waited after a hover ended | | Scenario "A tip that a timer takes away" |
| A second load opens each build at the height that the first load drew, where the proposal said the height of the look | "each later load of the screen in that look at the height that the load before it found" | Scenario "The height at a second load"; the proposal says the same now |
| A text that a closed panel hides below the window makes the window grow | "whether a box cuts it off or not" allows it | Scenario "A panel that is closed" |
| A page that turns a banner by a timer shows another banner under the pointer than at rest | "What a page changes by itself in the time that a hover and its end are granted counts as what the hover changed" allows it | Scenario "A banner that turns every three seconds"; the proposal names it among what is given up |
| A screen in one build alone is loaded once more for its hovers | "and for a screen that stands in one build alone" allows it | Scenario "The loads of a new screen with hovers" |

Asked: none

Dropped:

- "whose end the engine tells" of the time of a page: taken out of the requirement. No picture shows whether an end was told or found otherwise; the design holds it.
- "SHALL NOT wait for a span of the clock of the machine in which nothing changes" and "SHALL take no picture to learn whether a page rests": taken out of the requirement. The scenario "A timer of three seconds" shows that the clock is not waited for, and the design holds the two as decisions.
- "It SHALL wait for nothing else" after a hover: the scenarios "A layer that a timer draws late" and "A request that began before the hover" show it for a timer and for a request.
- The clock of a page starts at the time of the machine, so two runs write other seconds: the requirement "Both builds see the same clock and the same chance" sets the clock to the instant at which the run began. The sentence of the proposal that two runs take the same pictures was taken out.
- A script that draws one step a frame for 120 frames is drawn on its way, and two runs differ: the engine refuses on macOS the call that would give the frames by number. The proposal names it among what is given up, and its sentence on two runs was taken out.
- A request without end makes the picture of a second look come 5 seconds after the change: the requirement says "after the load or after the change", and the proposal says the same now.

Not searched: the 16 scenarios and the four sentences of the table above.
