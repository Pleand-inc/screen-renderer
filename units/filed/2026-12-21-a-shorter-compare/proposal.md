# Proposal

## Why

A comparison in which each screen differs takes long. Measured on 2026-12-21 on a machine of 10 cores, with 1,023 screens of two apps in three looks, each with `"hover": true`, and a change that every screen shows: 2,462 s. The engine's use of the processor is the limit, not the apps and not the waits: 7 of 10 cores are busy with four screens at once, and 9.5 with eight.

Where the time goes, by the time of the lanes:

- The second load, which confirms a difference, takes 42%. It takes a series of pictures 250 ms apart until three in a row are the same.
- The first load takes 21%, the hovers 33%.
- By step, pictures take 37%, the wait for rest 17%, and the waits between pictures 9%.
- Each picture is as high as the look. Where a page fills the window and its content scrolls inside, the look has to be high for the content to show, and a look of 16,384 pixels gives pictures of 16,384 pixels for content that ends at 1,010 pixels on half of the screens of one app.

The tool finds the rest of a page by watching: it waits until nothing changed for 100 ms, and takes pictures in a row to see whether they agree. The engine can say it: it holds the time of a page, runs through as much of it as the tool grants without waiting, and tells when it has passed. A timer of three seconds then costs no three seconds, and what the timers of a page have drawn at its picture no longer depends on how fast the machine is.

Tried in a copy of the tool on the same screens: with the rest told by the engine, a height fitted to the content, the hovers on the pages of the second load and ten screens at once, the comparison took 593 s. On a sample of 129 screens, each screen got the verdicts of the tool as it is in each look, and two runs gave the same bytes in each picture and each cut; two runs of the tool as it is differ in some.

## What Changes

- **A look can grow.** A look of the request may name `grows`, a step in pixels. The page is then opened at the height of the look at its first load, and at the height that the load before found at each later one, and the window is made higher by whole steps until the content ends in it, up to 16,384 pixels. Both builds of a screen are drawn at one height. A look without `grows` is drawn at its height, as now.
- **The engine tells the rest.** The tool holds the time of each page. After a load, or a change of the look or of the height, it grants 5,000 ms of that time, which the engine runs through without waiting and stops while a request is open. Then it makes rounds, each of one frame and 1,000 ms of that time, until a round changes no element, ten at most. The picture is taken then, or 5 seconds of the clock of the machine after the load or the change. The wait of 100 ms without a change goes.
- **The second load takes one picture**, when the page rests as at the first load. The series of pictures goes.
- **A hover gets 1,000 ms of the time of the page**, then the requests that it began and rounds as after a load, in place of two frames. A layer that a timer draws within that time now shows.
- **The hovers of a look are made on the pages of its second load**, where it got one, with the pictures of that load as the pictures at rest. A screen that differs at rest and asks for its hovers is loaded twice in each build, not three times.
- **As many screens are compared at once as the machine has cores**, in place of four at most.
- The engine draws its frames with its limit of 60 a second again.

`materials.json`, `cuts/` and `pictures/` keep their shape. A request without `grows` is read as it is now.

What this gives up:

- A page that draws without changing an element, such as a `canvas` that a script fills frame by frame, gets the first round alone and is drawn as it is after it.
- What a timer writes after a round without a change, such as a word 8 seconds after the load, is not in the picture. The tool as it is waits for nothing after 100 ms without a change.
- A video is not played by the time of the page, and is drawn as it is without it.
- A script that draws one fixed step in each frame, for more frames than the rounds give, is drawn on its way, and two runs can differ in it. A script that draws by the time that passed is at its end after a round.
- A hover and its end take 2 seconds or more of the time of the page each. What a page changes by itself in that time, such as a banner that turns every three seconds, counts as what the hover changed, and the kinds after it are named `page changed`. Now a hover takes as much time of the page as it takes of the clock.
- In a look that grows, what stands at the foot of the window stands at the foot of the fitted height, and a part of the background is as high as the picture. One change of the background that every screen shows is told as one change for each height of a picture and not as one: 133 changes against 61 on the screens of the trial, with the same screens under them at 1440 pixels.
- The time of a page is an experimental part of the protocol of the engine.

What this does not do:

- It does not change which elements are hovered, how a hover is made, how a hover is read, or the rule of a changed part.
- It does not shorten the check after a hover. Reading only the elements that changed took 30 s less on the trial, and said "unchanged" where the whole reading said "changed" in 10 of 2,298 checks.
- It does not ask the engine for each frame: the engine refuses that on macOS.
