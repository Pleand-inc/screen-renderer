# Proposal

## Why

The tool draws a screen at rest alone. A change that shows only while the pointer is over an element, such as the overlay of a row that takes a round corner inside a box with straight sides, passes a comparison with no change told, and the agent that judges the comparison says that it could not look at it. An agent that reviews how the elements of one build answer the pointer has no tool for it either, and writes a script of its own for each review.

## What Changes

A screen gets a second state beside the one at rest: the pointer over an element that can be pressed. The tool finds those elements by itself, moves the pointer over one of each kind, and takes a picture.

```text
screen-renderer compare request.json --out changes     a screen with "hover": true is compared under the pointer too
screen-renderer hovers request.json --out hovers       one build: each kind of pressed element at rest and under the pointer
```

- An element can be pressed when it is a link, a button, a control of a form, an element with a role of one of those, an element that takes the focus, or one that sets the pointer of a hand. The request names no element.
- Elements of one screen that have the same tag, the same styles and the same size at rest are one kind, and the first of a kind is the one that the pointer is moved over.
- `compare` takes `"hover": true` on a screen. For such a screen it loads both builds once more, pairs their elements, and compares what the pointer changes over each pair. A difference is told as a change with the state `hover` and the element under the pointer, after a second load showed it too. Of the elements of the build after that have no pair, and of those of a screen that stands in the build after alone, one of each kind is told with its pictures and compared with nothing.
- `hovers` takes a request that names one running build, and writes for each kind a cut at rest and a cut under the pointer, the values of the element that differ between the two, and the kinds over which the pointer changes nothing.
- A change at rest holds the state `rest`. The other parts of `materials.json` keep their meaning.

Measured on 2026-12-19 with a browser of another tool, not with the code of this unit: four screens of one app held 11 to 35 elements that can be pressed, of 8 to 13 kinds; the pointer moved over one and a whole picture taken cost 81 to 95 ms. The time of a run of the tool is measured when it is built.

What this does not do:

- It does not press, type, scroll or give the focus. What an element shows when it is pressed or focused is not drawn.
- It moves the pointer over one element of a kind. An element that looks as the first of its kind does at rest and answers the pointer in another way, by where it stands or by a class, is missed.
- After each hover the pointer leaves the page. When the page does not come back to what it was at rest, such as with a menu that stays open, the elements that are left on that page are named as not hovered.
- It moves the pointer to the middle of an element. An element whose middle another element covers is named as not hovered.
- A look with a touch screen has no hover, and none is drawn in it.
- What appears under the pointer after a delay of the app, such as a tooltip that waits, is drawn only when it is there when the page rests.

## Capabilities

### New Capabilities

### Modified Capabilities

- `command`: a screen of a request can ask for its hovers, and the call `hovers` draws those of one build.
- `pictures`: which elements the pointer is moved over, when the picture under the pointer is taken, and when a difference under the pointer is told.
- `materials`: the state of a change, the element under the pointer, and the part `hovers`.
