# Proposal

## Why

The tool finds what a hover changes by moving the pointer over an element, waiting until the page rests, and taking a whole picture, twice for each hover. A hover takes 426 ms that way, of which about 410 ms are the two waits of 100 ms and the two pictures. A comparison with `"hover": true` on each of 46 screens takes 108 s, and 23 s without the hover.

What a style sheet shows under `:hover` is set before the pointer comes: the browser gives it when the element is put into that state, in the next frame, and its values can be read. Neither the pointer, nor a wait, nor a picture is needed to know whether two builds show the same.

Measured on 2026-12-20 on one page of 3,838 elements with 154 kinds of elements that can be pressed, in a headless Chromium:

- With the element and each of its ancestors put into the state of `:hover`, and the events of a mouse that comes over it given to it by script, 40 of the 42 kinds that show a look under the pointer gave a cut with the bytes of the cut under the pointer. Without the events 33 did; the others show a layer that a script draws.
- Reading the box and 32 styles of each element and of its `::before` and `::after` in that state, and comparing with the same reading at rest, gave the verdict of two pictures under the pointer, changed or not, for 147 of 151 kinds: 42 changed in both, 105 in neither, 1 in the pictures alone and 3 in the reading alone. Reading every computed property in place of the 32 gave the same four.
- One such reading took 42 ms, and one hover 84 ms with the calls that set the state.

## What Changes

- The tool hovers an element without moving the pointer: it puts the element that the middle of the box shows, and each ancestor of it, into the state of `:hover`, and gives that element, and each ancestor for the events that do not bubble, the events of a mouse that comes over it. It ends a hover by taking the state away and giving the events of a mouse that leaves.
- After an element is hovered the tool puts each animation at its end, waits one frame, for each request that the page began since and one frame after them, and for nothing else. It waits the same way after a hover ended. The wait until the page rests goes.
- In a comparison, what a hover changes is read: the boxes, the texts and the styles of the elements and of their `::before` and `::after`, and what a `canvas` shows, against the same reading at rest. A hover that changes the same in both builds is done, and no picture of it is taken. Only a hover that changes otherwise in one build gets its pictures, at once and while it is hovered, and from there the tool tells it as it does now: by the points of the pictures, and only when a second load shows it.
- Whether the page came back to rest after a hover is read, and no picture is taken for it.
- `hovers`, and a hover of the build after that has no pair, still take their pictures, since the pictures are what they give. They hover in the same way.

`materials.json`, `cuts/` and `pictures/` keep their shape. A request is read as it is now.

What this gives up:

- A script that draws later than the next frame after the event, without a request, is not waited for. The tool now catches one that draws within the 100 ms of the wait.
- A script that asks whether an event comes from the user gets the answer no.
- A hover whose difference between the builds shows in no value that is read, such as a `mask`, is not told.

What this does not do:

- It does not change which elements are hovered, how kinds are made, or the rule of an element whose middle is covered.
- It does not change the number of lanes or the size of a picture.
