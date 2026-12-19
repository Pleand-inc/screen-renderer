# pictures

## Purpose

A picture is what a screen looks like at rest in one look. Two pictures of one screen say which parts of it changed.

## Requirements

### Requirement: The first pictures of a screen come from one load

The tool SHALL load a screen once in each build, in the first look of the request, and take one picture of it in each look from that load. What a screen draws only when it is loaded in another look than the first is not compared.

#### Scenario: A screen that did not change

- **WHEN** a screen is compared in three looks and is the same in both builds
- **THEN** each app is asked for its address once, and no change is told

#### Scenario: A change in one look alone

- **WHEN** a word changes that a style shows only below 400 pixels, and the looks are 1440 and 360 wide
- **THEN** the change is told at 360 alone

#### Scenario: A part that only a load in another look draws

- **WHEN** a screen draws a menu only when it is loaded at 360, whatever its width is later, the first look is 1440 wide, and a word of the menu changes
- **THEN** no change is told

### Requirement: A first picture is taken when the page rests

A page rests when nothing in it has changed for 100 ms, its fonts are loaded and no request that it made is open. Each first picture SHALL be taken when the page rests in its look, or 5 seconds after the load or after the change of the look when it does not.

#### Scenario: A word that changes shortly after the load

- **WHEN** a screen of both builds takes another word 60 ms after it loads, and rests
- **THEN** its first picture holds that word

#### Scenario: A word that comes with a request

- **WHEN** a screen asks its app for a word as it loads, the answer takes 400 ms, and the word differs between the builds
- **THEN** the change is told

#### Scenario: A font that comes late

- **WHEN** the font of a screen takes 400 ms to arrive
- **THEN** its first picture shows the words in that font

#### Scenario: A screen that takes another word after its width changed

- **WHEN** a screen writes another word 60 ms after its width changed
- **THEN** its first picture at the second look holds that word

#### Scenario: A page that never rests

- **WHEN** a page changes a text every 50 ms without end, and another holds a request open without end
- **THEN** the first picture of each is taken 5 seconds after its load, and the run goes on

### Requirement: A picture shows no caret and no animation under way

Before a picture is taken, the caret SHALL be hidden and each animation ended.

#### Scenario: A caret and an animation

- **WHEN** a screen has the focus in a field, and holds a box that fades in over 10 seconds and a mark that turns without end
- **THEN** its picture shows no caret, the box as it is after the animation, and the mark as it is without one

### Requirement: A difference is told only when a second load shows it

When a part differs in a look, the tool SHALL load the screen again in both builds, in that look alone, and take its picture at that load when three pictures in a row, each 250 ms or more after the one before, are the same, or the twelfth when no three in a row are. A part SHALL count as changed when it overlaps a part that differs at that second load. A screen that stands in one build alone SHALL be taken as at the second load.

#### Scenario: A difference in one load alone

- **WHEN** the pictures of a screen differ in a part at the first load and not at the second
- **THEN** no change is told

#### Scenario: Differences in two places

- **WHEN** the pictures differ at the top at the first load, and at the foot alone at the second
- **THEN** no change is told

#### Scenario: A screen that rests late

- **WHEN** a screen of both builds draws another picture every 100 ms for 1,500 ms after it loads, and then rests
- **THEN** no change is told, and the picture of its second load is the one at rest, taken less than 1,000 ms after the rest

#### Scenario: Two pictures that agree before the screen changes

- **WHEN** the first two pictures of a second load are the same, and the third and each after it are another
- **THEN** its picture is the fifth

#### Scenario: A picture that changes every 200 ms

- **WHEN** a screen takes another color 200, 400 and 600 ms after it loads, and then rests
- **THEN** the picture of its second load has the last color

#### Scenario: A screen that never rests

- **WHEN** a screen draws another picture every 100 ms without end
- **THEN** the twelfth picture of its second load is taken

#### Scenario: A new screen that rests late

- **WHEN** a screen that stands in the build after alone draws another picture every 100 ms for 1,500 ms after it loads, and then rests
- **THEN** its picture in each look is the one at rest

### Requirement: What is told of a change comes from the second load

The cuts, the whole pictures and the facts of a change SHALL come from the second load.

#### Scenario: A screen that chooses its content by the width at its load

- **WHEN** a screen of both builds draws a menu when it is loaded at 1440 and none when it is loaded at 360, whatever its width is later, and a word under the place of the menu changes
- **THEN** the change at 360 holds whole pictures and cuts without a menu, and the place at which these show the word

### Requirement: A part that differs at each load is told apart from a change

When the pictures of the first and of the second load of one build differ in a changed part, the tool SHALL load that build a third time, as at the second load. A part in which the second and the third picture of one build differ SHALL be told as one that differs at each load, and not as a change. What differs between the builds and is the same at both of these loads is told as a change.

#### Scenario: A number that the server writes anew

- **WHEN** the server of both builds writes another number at each request, and a word beside it changes
- **THEN** the change of the word is told, and the part of the number is told as one that differs at each load, with the screen and the look

#### Scenario: A screen that had not come to rest at the first load

- **WHEN** the first picture of a screen after shows a place that fills later, and its second and third loads show the same content, which differs from that of the build before
- **THEN** the change is told

#### Scenario: A change that is the same at each load

- **WHEN** a word changes and the pictures of both loads of each build are the same
- **THEN** each build is loaded twice and not a third time

### Requirement: A part changes when its points differ enough to be seen

The tool SHALL compare two pictures in squares of 24 pixels. A square changed when one of its points differs by more than 8 of 255 steps in red, green or blue, or when more than half of the points of the square differ at all. A square that the edge of the picture cuts is held only to the first of the two. Where one picture is larger than the other, what it has more SHALL count as changed.

#### Scenario: A thin line

- **WHEN** a line one pixel high takes a color 8 steps lighter in red, green and blue, and in three more runs one that is 9 steps lighter in one of the three alone
- **THEN** the first run tells no change, and each of the others tells it

#### Scenario: Many faint points

- **WHEN** 289 of the 576 points of one square take a color one step lighter, and in a second run 288
- **THEN** the first run tells the change, and the second does not

#### Scenario: Faint points at the edge

- **WHEN** each point of a square that the edge cuts to 10 pixels takes a color one step lighter
- **THEN** no change is told

#### Scenario: A screen that became higher

- **WHEN** a white screen of 1,000 pixels becomes one of 1,100 that is white too
- **THEN** a change is told that lies in the last 100 pixels, or reaches less than 24 above them

### Requirement: Changed squares that are near make one part

Changed squares with at most one square between them, in each direction, SHALL make one part. What moved counts as changed, so that a part holds what stands below something that was added.

#### Scenario: Squares that are near and far

- **WHEN** two changed squares have one unchanged square between them, and two others have two
- **THEN** the first two make one part, and the other two make two

#### Scenario: A line that moves what stands below it

- **WHEN** a line is added at the top of a list of 20 lines that fill the screen, and a word of the last line changes
- **THEN** one change is told, which names the new line and the word

### Requirement: The same change of several places is one change

Parts with the same points before and the same points after, at any place and on any screen, SHALL be one change of one look.

#### Scenario: A word of a menu

- **WHEN** a word of a menu that 20 screens draw changes, and the request names two looks in which the menu looks different
- **THEN** two changes are told, each with 20 screens

#### Scenario: One change at several places

- **WHEN** a mark takes another color that one screen draws at three places far from each other, and another screen at one
- **THEN** one change is told with 2 screens and 4 places

#### Scenario: Two changes on one screen

- **WHEN** a word at the top of a screen and the color of a line at its foot change
- **THEN** two changes are told

### Requirement: Both builds see the same clock and the same chance

Each load SHALL begin at the instant of the clock at which the run began, go on from there, and draw the same numbers from `Math.random` and `crypto`.

#### Scenario: A screen that shows the time and random numbers

- **WHEN** a screen of both builds writes `Date.now()`, `new Date()`, `Math.random()`, `crypto.getRandomValues()` and `crypto.randomUUID()` as it loads, the first two cut to the minute
- **THEN** no change is told, and the time is the one at which the run began

#### Scenario: A clock that goes on

- **WHEN** a screen writes how many milliseconds passed between its load and a timer of 300 ms
- **THEN** it writes 300 or more

### Requirement: A screen that cannot be compared is named and does not end the run

In a look, the tool SHALL compare no screen whose answer has a status of 500 or more in a build, or is no page, such as a file to download, that shows points of one color alone in each build in which it stands, or that is higher than the height of the look. It SHALL name each in `materials.json` with its address, its scene, the look, the build and the reason, and go on with its other looks and with the other screens.

#### Scenario: Each reason

- **WHEN** one screen answers with 500 in the build after, one is white in both builds, one is 5,000 pixels high in a look of 4,000, one answers with a file to download in both builds, and a fifth changes a word
- **THEN** the first four are named with their address, scene, look, build and reason, where the build of the second is both, and the change of the fifth is told

#### Scenario: A screen that is too high in one look

- **WHEN** a screen is 5,000 pixels high at 360 and 2,000 at 1440, the height of both looks is 4,000, and a word of it changes
- **THEN** the change is told at 1440, and the screen is named as not compared at 360

#### Scenario: A screen that is white in one build

- **WHEN** a screen shows words in the build before and is white in the build after
- **THEN** it is told as a change

#### Scenario: A new screen that is white

- **WHEN** a screen that stands in the build after alone is white
- **THEN** it is named as not compared, and not told as new

#### Scenario: A page that is not found

- **WHEN** an address answers with 404 and a page in both builds, and a word of that page changes
- **THEN** the change is told

### Requirement: A page that gives no picture is loaded once more

When a page gives no picture within 60 seconds, the tool SHALL load the screen again in a new page. When that one gives none either, the screen SHALL be named as not compared. When more than ten pages of a run gave no picture at their first load, the command SHALL end with the status 1 and name the last of them.

#### Scenario: A picture at the second asking

- **WHEN** a page hangs at its first load, and the screen gives a picture at its second
- **THEN** the screen is compared, and the page that hung is closed

#### Scenario: A screen that never gives a picture

- **WHEN** a screen gives no picture at two loads, and another changes a word
- **THEN** the first is named as not compared with that reason, and the change of the second is told

#### Scenario: A picture that is late

- **WHEN** a page gives its picture 55 seconds after it was asked for
- **THEN** the screen is compared without another load

#### Scenario: More pages than ten

- **WHEN** ten pages give no picture at their first load, and in a second run eleven
- **THEN** the first run compares, and the second ends with 1 and names the eleventh
