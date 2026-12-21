# pictures

## Purpose

A picture is what a screen looks like in one look, at rest or with the pointer over one element. Two pictures of one screen say which parts of it changed.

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

A page rests when 5,000 ms of its time have passed since its load, or since the change of its look or of its height, its fonts are loaded, and the rounds after that are made. During these the time of the page SHALL stand still while a request that the page made is open. Each first picture SHALL be taken when the page rests in its look, or 5 seconds of the clock of the machine after the load or after the change when it does not.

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
- **THEN** the first picture of the first is taken after ten rounds, that of the second 5 seconds after its load, and the run goes on

#### Scenario: A screen that takes another word after its height changed

- **WHEN** a screen in a look that grows writes another word 60 ms after its height changed
- **THEN** its first picture holds that word

#### Scenario: A request that stays open at the second look

- **WHEN** a page holds a request open without end and is compared in two looks
- **THEN** its first picture at the second look is taken 5 seconds after the change of the look

#### Scenario: A timer that waits for an answer

- **WHEN** a screen asks its app for a word as it loads, the answer takes 400 ms, and a timer of 100 ms that began with the request writes the word when the answer is there and nothing when it is not
- **THEN** its first picture holds that word

### Requirement: A picture shows no caret and no animation under way

Before a picture is taken, the caret SHALL be hidden and each animation ended.

#### Scenario: A caret and an animation

- **WHEN** a screen has the focus in a field, and holds a box that fades in over 10 seconds and a mark that turns without end
- **THEN** its picture shows no caret, the box as it is after the animation, and the mark as it is without one

### Requirement: A difference is told only when a second load shows it

When a part differs in a look, the tool SHALL load the screen again in both builds, in that look alone, and take one picture of it at that load, when the page rests as for a first picture. A part SHALL count as changed when it overlaps a part that differs at that second load. A screen that stands in one build alone SHALL be taken as at the second load.

#### Scenario: A difference in one load alone

- **WHEN** the pictures of a screen differ in a part at the first load and not at the second
- **THEN** no change is told

#### Scenario: Differences in two places

- **WHEN** the pictures differ at the top at the first load, and at the foot alone at the second
- **THEN** no change is told

#### Scenario: A screen that rests late

- **WHEN** a screen of both builds draws another picture every 100 ms for 1,500 ms after it loads, and then rests
- **THEN** no change is told, and the picture of its second load is the one at rest

#### Scenario: Two pictures that agree before the screen changes

- **WHEN** a screen is the same for 600 ms after it loads, takes another color then, and rests
- **THEN** the picture of its second load has that color, and each app is asked for no picture of that load but this one

#### Scenario: A picture that changes every 200 ms

- **WHEN** a screen takes another color 200, 400 and 600 ms after it loads, and then rests
- **THEN** the picture of its second load has the last color

#### Scenario: A screen that never rests

- **WHEN** a screen draws another picture every 100 ms without end
- **THEN** one picture of its second load is taken, after ten rounds

#### Scenario: A menu that a load at 1440 alone draws

- **WHEN** a screen of both builds draws a menu when it is loaded at 1440 and none when it is loaded at 360, whatever its width is later, and a word beside the place of the menu changes at 360 alone
- **THEN** the picture of its second load shows no menu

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

### Requirement: The pointer is moved over each kind of element that can be pressed

An element can be pressed when it is an `a` with `href`, a `button`, an `input`, a `select`, a `textarea`, a `summary` or a `label`; when its role is `button`, `link`, `tab`, `menuitem`, `option`, `checkbox`, `radio` or `switch`; when it holds `tabindex` of 0 or more; or when its pointer is `pointer` and that of its parent is not. An element that is disabled, or whose box is empty, cannot. Elements of one screen in one look that have the same tag, the same value of each style that the materials tell of an element, and the same width and height at rest are one kind, whatever they show under the pointer. The tool SHALL hover the first element of each kind, in the order of the page, and no other.

#### Scenario: Three links of one kind and a button

- **WHEN** a screen holds three links that look alike and a button, and each takes another color under the pointer
- **THEN** two hovers are drawn, that of the first link and that of the button

#### Scenario: Each element that can be pressed

- **WHEN** a screen holds one element for each tag, each role and each of the two other ways that make an element one that can be pressed, each of another size, and with them a `div` without any of them, an `a` without `href`, a `div` with `tabindex` of -1, and a `span` inside a `div` whose pointer is `pointer`
- **THEN** a hover is drawn for each of the first and none for the four others

#### Scenario: A disabled button and an empty link

- **WHEN** a screen holds a button that is disabled and a link whose box is empty
- **THEN** no hover is drawn

#### Scenario: What makes another kind

- **WHEN** a screen holds a link, a link that is wider, one that is higher, one of another color at rest, and a `button` that looks as the first link does
- **THEN** five hovers are drawn

#### Scenario: Two links that differ under the pointer alone

- **WHEN** two links look alike at rest and take different colors under the pointer
- **THEN** one hover is drawn, that of the first

#### Scenario: A kind is of one screen in one look

- **WHEN** two screens hold the same link, and are drawn in two looks without a touch screen
- **THEN** the pointer is moved over the link on each screen in each look

#### Scenario: Where the pointer stands

- **WHEN** a link is 200 pixels wide and 40 high, and only its middle fifth takes another color while the pointer is over that fifth
- **THEN** its picture under the pointer shows that color

#### Scenario: Each style that makes another kind

- **WHEN** for each style that the materials tell of an element, a screen holds a link that differs from the first link in that style alone
- **THEN** a hover is drawn for the first link and one for each of the others

### Requirement: What a hover shows is taken at the end of each animation

After an element is hovered, the tool SHALL put each animation at its end, as for a first picture, grant the page 1,000 ms of its time, and make rounds. After that grant, and after the grant of each round before the round is asked what it changed, it SHALL wait for each request that the page began since the hover, until it ends or 5 seconds of the clock of the machine passed since the hover. During a hover the time of the page SHALL NOT stand still for a request, so that one that began before the hover is not waited for. It SHALL wait for nothing else before it reads the page or takes a picture of it, and it SHALL wait in the same way after it ended a hover. What a page changes by itself in the time that a hover and its end are granted counts as what the hover changed. The pictures at rest of a screen SHALL be taken with no element hovered.

#### Scenario: A color that changes over 300 ms

- **WHEN** a link changes its color under the pointer with a transition of 300 ms
- **THEN** its picture under the pointer shows the color at the end of the transition

#### Scenario: A color that changes over ten seconds

- **WHEN** a link changes its color under the pointer with a transition of ten seconds
- **THEN** its picture under the pointer shows the color at the end of the transition

#### Scenario: A tip that a timer takes away

- **WHEN** a script takes the tip of a link out of the page with a timer, 300 ms after the mouse left the link, and the screen holds a second kind
- **THEN** both kinds are hovered, and the picture under the pointer of the second shows no tip

#### Scenario: A banner that turns every three seconds

- **WHEN** a screen shows another banner every three seconds of its time, and holds three kinds of links
- **THEN** the hover of the first kind is drawn, and the first element of each of the two other kinds is named as not hovered with the reason `page changed`

#### Scenario: A picture that the pointer loads

- **WHEN** a link shows under the pointer a picture that the app answers after 400 ms
- **THEN** its picture under the pointer shows that picture

#### Scenario: An animation without end under the pointer

- **WHEN** a link turns without end while the pointer is over it
- **THEN** its picture under the pointer is taken, and two runs take the same

#### Scenario: The pictures at rest of a screen with hovers

- **WHEN** a screen whose first element is a link at its upper left corner is compared with `"hover": true` in two looks
- **THEN** the pictures at rest of both looks show the link as it is without the pointer

#### Scenario: A layer that a script draws in the next frame

- **WHEN** a script sets a state on `pointerenter` and draws a layer from it in the next frame
- **THEN** the picture under the pointer shows the layer

#### Scenario: A layer that a timer draws

- **WHEN** a script draws a layer half a second after `pointerenter`, with a timer and without a request
- **THEN** the picture under the pointer shows the layer

#### Scenario: A layer that a timer draws late

- **WHEN** a script draws a layer four seconds after `pointerenter`, with a timer and without a request, and changes nothing before
- **THEN** the picture under the pointer shows no layer

#### Scenario: A request that does not end

- **WHEN** a link begins under the pointer a request that the app never answers
- **THEN** its picture under the pointer is taken 5 seconds after the hover

#### Scenario: A request that began before the hover

- **WHEN** a page holds a request that began before the first hover and that the app never answers, and a link that takes another color under the pointer
- **THEN** its picture under the pointer is taken without the wait of 5 seconds

#### Scenario: A list that a script writes from an answer

- **WHEN** a script asks the app for a list when a mouse comes over a button, and writes the list into the page when the answer came after 400 ms
- **THEN** the picture under the pointer shows the list

#### Scenario: A request that a timer begins under the pointer

- **WHEN** a script begins, 1,200 ms after a mouse came over a button, a request that the app answers after 400 ms, and writes the answer into the page
- **THEN** the picture under the pointer shows the answer

#### Scenario: Two pictures of other heights that the pointer loads

- **WHEN** a link of a comparison shows under the pointer a picture that the app answers after 400 ms, 40 pixels high in the build before and 80 in the build after
- **THEN** one change with the state `hover` is told

### Requirement: Each hover starts from the page at rest

After what a hover shows is read or drawn, the tool SHALL end the hover and read the page as it reads what a hover changes. When that reading differs from the reading at rest of that page, the first element of each kind of that page in that look that was not hovered yet SHALL be named as not hovered, with the reason `page changed`, and the pointer is moved over none of them. No other element of a kind is named.

#### Scenario: A menu that stays

- **WHEN** the pointer over the first of three kinds of a screen, each of two elements, opens a menu that stays when the pointer leaves
- **THEN** the hover of the first kind is drawn, the first element of each of the two other kinds is named as not hovered with the reason `page changed`, and no second element of a kind is named

#### Scenario: A layer that goes with the pointer

- **WHEN** each of three kinds of a screen shows a layer under the pointer that goes when the pointer leaves
- **THEN** three hovers are drawn, and none shows the layer of another

#### Scenario: A color that stays

- **WHEN** a script gives a button another color on `mouseenter` and leaves it when the pointer leaves, and the screen holds a second kind
- **THEN** the element of the second kind is named as not hovered with the reason `page changed`

#### Scenario: A color that goes over 300 ms

- **WHEN** a link loses its color of the pointer with a transition of 300 ms, and the screen holds a second kind
- **THEN** both kinds are hovered, and none is named as not hovered

#### Scenario: The kinds after a menu that stays

- **WHEN** the pointer over the first of two kinds opens a menu that stays, and the second kind would draw a layer under the pointer
- **THEN** no hover of the second kind is drawn, and no picture shows its layer

### Requirement: An element whose middle is covered is not hovered

An element whose middle shows another element that is not inside it SHALL be named as not hovered, with the reason `covered`, and the pointer is not moved to it. In a comparison, a pair of which one element is covered is not hovered in either build.

#### Scenario: A link under a layer

- **WHEN** a layer that cannot be pressed covers the middle of a link, and the layer takes another color under the pointer
- **THEN** no hover of the link is drawn, the link is named as not hovered with the reason `covered`, and no picture shows the layer in that color

#### Scenario: A link whose middle shows its own text

- **WHEN** the middle of a link shows a `span` inside the link
- **THEN** the hover of the link is drawn

#### Scenario: A link covered in the build before alone

- **WHEN** a link is covered in the build before alone, and takes another color under the pointer in the build after
- **THEN** no change with the state `hover` is told, no hover of the link is held, and the link is named as not hovered in the build before

### Requirement: What the pointer changes is compared between the two builds

For a screen that asks for its hovers, the tool SHALL hover the elements of a look on the pages of the second load of that look, with the pictures of that load as the pictures at rest, where the look got a second load. For its other looks, and for a screen that stands in one build alone, it SHALL load once more than for the comparison at rest. It SHALL pair the elements of the two builds as it pairs them for the differences. Two pairs are of one kind when their elements are of one kind in the build before and of one kind in the build after, and the pointer is moved over the first pair of each kind, in both builds. For a pair whose hover is drawn, what the pointer changes is the points of the picture under the pointer that differ from the picture at rest of the same page, counted from the upper left corner of the element, and the hover differs when what the pointer changes in one build differs from what it changes in the other, by the rule of a changed part. Of the elements of the build after that can be pressed and have no pair, the first of each kind SHALL be drawn at rest and under the pointer and compared with nothing.

#### Scenario: A corner that differs under the pointer alone

- **WHEN** a row draws a layer under the pointer, the layer has round corners in the build before and straight ones in the build after, and the row at rest is the same in both
- **THEN** one change is told with the state `hover`, and none with the state `rest`

#### Scenario: A link that a longer text moved

- **WHEN** a text above a link takes one more line in the build after, so that the link stands lower, and the link takes the same color under the pointer in both
- **THEN** one change is told with the state `rest`, and none with the state `hover`

#### Scenario: A number that the server writes anew

- **WHEN** a screen writes another number at each load beside a link that takes the same color under the pointer in both builds
- **THEN** no change with the state `hover` is told

#### Scenario: A difference too small to be seen

- **WHEN** the color of a link under the pointer differs between the builds by less than the rule of a changed part tells at rest
- **THEN** no change is told

#### Scenario: A pair that leaves its kind in the build after

- **WHEN** two links are of one kind in the build before, and the second is wider in the build after and takes another color under the pointer there alone
- **THEN** a change with the state `hover` is told for the second link

#### Scenario: Two links whose texts are swapped

- **WHEN** the links `One` and `Two` stand in the other order in the build after, are of two kinds, and take the same colors under the pointer in both builds
- **THEN** no change with the state `hover` is told

#### Scenario: Three buttons that the build after adds

- **WHEN** the build after holds three buttons that look alike and that the build before does not hold, and they take another color under the pointer
- **THEN** one of them is told among the hovers with a cut at rest and one under the pointer, and no change with the state `hover` is told

#### Scenario: The loads of a screen whose hovers do not differ

- **WHEN** a screen with `"hover": true` is the same in both builds at rest and under the pointer
- **THEN** each app is asked for its address twice

#### Scenario: The loads of a screen that differs at rest

- **WHEN** a word of a screen with `"hover": true` changes in its one look, and its link takes the same color under the pointer in both builds
- **THEN** each app is asked for its address twice, and the change of the word is told

#### Scenario: A screen that differs at rest in one of two looks

- **WHEN** a word of a screen with `"hover": true` changes at 360 alone, the looks are 1440 and 360 wide without a touch screen, and its link takes the same color under the pointer in both builds
- **THEN** each app is asked for its address three times, and the change of the word is told at 360 alone

#### Scenario: The loads of a new screen with hovers

- **WHEN** a screen with a link stands in the build after alone, once with `"hover": true` and once without `hover`
- **THEN** the app after is asked for its address once more with `"hover": true` than without

#### Scenario: Two pairs of one kind

- **WHEN** two links are of one kind in both builds, and the second takes another color under the pointer in the build after alone
- **THEN** no change with the state `hover` is told

### Requirement: A difference under the pointer is told only when a second load shows it

Where a hover of a screen differs, the tool SHALL load both builds once more and move the pointer over the elements of those hovers alone, and tell the difference only when it shows there too. What is told of the change comes from that load. A hover whose two loads of one build differ from each other SHALL be told among the places that differ at each load, and not as a change.

#### Scenario: A layer that one load draws by chance

- **WHEN** a link of the build after draws a layer under the pointer in the first load of its hovers alone
- **THEN** no change is told

#### Scenario: The loads of a screen with one hover that differs

- **WHEN** a screen holds four kinds, and one of them differs under the pointer between the builds, with a word under the pointer that reads `first` in the first load of the build after and `second` in each later one
- **THEN** each app is asked for the address three times, the pointer is moved over one element in the last load, and the change holds the word `second`

#### Scenario: A number under the pointer that the server writes anew

- **WHEN** a link of both builds shows under the pointer a number that differs at each load
- **THEN** no change is told, and the place is told among those that differ at each load

### Requirement: An element is hovered without the pointer of the engine

The tool SHALL hover an element without moving the pointer of the engine. It puts the element that the middle of the box shows, and each ancestor of that element, into the state that `:hover` matches, and gives that element, at that middle and as events of a mouse, `pointerover`, `mouseover`, `pointermove` and `mousemove`, and gives `pointerenter` and `mouseenter`, which do not bubble, to each of those ancestors from the outermost on and then to that element. It ends the hover by taking that state away, giving that element `pointerout` and `mouseout`, and giving `pointerleave` and `mouseleave` to that element and then to each of those ancestors. Where the specs say that the pointer is moved over an element, or that an element is under the pointer, they speak of an element that is hovered in this way.

#### Scenario: A row that answers the hover of its link

- **WHEN** a row takes another color by a rule of `:hover` of the row, and holds a link without such a rule
- **THEN** the picture under the pointer of the link shows the row in that color

#### Scenario: A layer that a script draws when a mouse comes

- **WHEN** a script draws a layer beside a button on `pointerenter` of a pointer whose type is `mouse`, and takes it away on `pointerleave`
- **THEN** the picture under the pointer of the button shows the layer, and the picture at rest of the next look does not

#### Scenario: A script that asks whether the event is of the user

- **WHEN** a script draws a layer beside a button on `mouseenter` only when the event is trusted
- **THEN** the picture under the pointer of the button shows no layer

#### Scenario: A page that counts the moves of the pointer

- **WHEN** a page counts each trusted `mousemove`, and holds three kinds that are hovered
- **THEN** the count is the same after the hovers as before them

#### Scenario: A link with a rule of its own

- **WHEN** a link takes another color by a rule of `:hover` of the link, and no ancestor holds such a rule
- **THEN** its picture under the pointer shows that color, and the picture at rest of the next look shows the link in its color at rest

#### Scenario: Each event of a mouse that comes

- **WHEN** for each of `pointerover`, `pointerenter`, `mouseover`, `mouseenter`, `pointermove` and `mousemove`, a script writes the name of the event and the place it holds into the page when a button gets it
- **THEN** the picture under the pointer of the button shows the six names, each with the middle of the box of the button

#### Scenario: Each event of a mouse that leaves

- **WHEN** for each of `pointerout`, `pointerleave`, `mouseout` and `mouseleave`, a script takes one of four marks away when a button gets it, and the marks are drawn when a mouse comes
- **THEN** the picture under the pointer shows the four marks, and the picture at rest of the next look shows none

#### Scenario: A menu that the row of a link opens

- **WHEN** the middle of a link shows a `span` inside it, and a script opens a menu when the `li` around the link gets `mouseenter`, and closes it on `mouseleave`
- **THEN** the picture under the pointer of the link shows the menu, and the picture at rest of the next look does not

### Requirement: A hover is drawn only when it changes otherwise in one build

The tool SHALL read a page as follows: of each element, and of its `::before` and its `::after`, the box, the text, each style that the materials tell of an element, and `outline`, `text-decoration`, `text-shadow`, `fill`, `stroke`, `filter`, `backdrop-filter` and `clip-path`; and of each `canvas` what it shows. What a hover changes by the reading is each element that the reading under the pointer holds and the reading at rest of the same page does not, each that the reading at rest alone holds, and each value of an element that differs between the two, with each box counted from the upper left corner of the hovered element.

For a pair of a comparison, when what the hover changes by the reading is the same in both builds, the hover does not differ, and the tool SHALL take no picture of it. When it is not the same, the tool SHALL take the picture under the pointer of both builds while the element is hovered, before the hover of another element, and the hover is drawn.

#### Scenario: Hovers that change the same take no picture

- **WHEN** a screen holds four kinds that take another color under the pointer, the same in both builds
- **THEN** the engine is asked for no picture after the pictures at rest

#### Scenario: One hover of four that changes otherwise

- **WHEN** a screen holds four kinds, and one of them takes blue under the pointer in the build before and red in the build after
- **THEN** one change with the state `hover` is told, and the engine is asked for pictures under the pointer of that kind alone

#### Scenario: A layer of a style sheet whose corner differs

- **WHEN** a `::before` of one link and an `::after` of another draw a layer under the pointer, each with round corners in the build before and straight ones in the build after, and no value of the links themselves differs
- **THEN** two changes with the state `hover` are told

#### Scenario: Each value that is read

- **WHEN** for each value that the reading holds, a screen holds a link that takes that value under the pointer in the build after alone, so that its points differ
- **THEN** a change with the state `hover` is told for each

#### Scenario: A layer that a script draws in one build alone

- **WHEN** a script draws a layer beside a button when a mouse comes, in the build after alone
- **THEN** one change with the state `hover` is told

#### Scenario: A canvas that draws otherwise under the pointer

- **WHEN** a `canvas` draws a red mark when a mouse comes over it in the build before and a blue one in the build after
- **THEN** one change with the state `hover` is told

#### Scenario: A mask that differs under the pointer

- **WHEN** a link takes a `mask` under the pointer in the build after alone, and no value that the reading holds differs
- **THEN** no change is told

#### Scenario: A row that moves under the pointer by the same in both builds

- **WHEN** a link stands 40 pixels lower in the build after, and under the pointer a layer opens 8 pixels below the link in both builds
- **THEN** no change with the state `hover` is told

#### Scenario: A mark that goes under the pointer in one build alone

- **WHEN** a link holds a mark that a rule of `:hover` takes out of the page in the build after alone
- **THEN** one change with the state `hover` is told

#### Scenario: A hover that differs before a menu that stays

- **WHEN** the first of two kinds takes blue under the pointer in the build before and red in the build after, and the pointer over the second opens a menu that stays
- **THEN** the change of the first kind is told, and none of its pictures shows the menu

### Requirement: The time of a page passes as the tool grants it

The time of a page is what its timers and its clock see. The tool SHALL hold it from before the page loads, and let it pass only by a grant of a number of milliseconds, which the engine runs through without waiting for the clock of the machine.

#### Scenario: A timer of three seconds

- **WHEN** a screen of both builds writes a word three seconds after it loads
- **THEN** its first picture holds that word, and is taken less than two seconds after the load

#### Scenario: A clock between two timers

- **WHEN** a screen writes, at a timer of three seconds, how many milliseconds of its clock passed since its script began, while other pages are drawn at once
- **THEN** its first picture holds the same number in two runs

### Requirement: Rounds are made until one changes no element

A round is made of three steps: the tool puts each animation at its end, lets the page draw one frame, and grants 1,000 ms of the time of the page. Where a requirement asks for rounds, the tool SHALL make them until one changes no element of the page, which is one that adds none, takes none away and gives none another attribute or another text, and ten at most.

#### Scenario: A bar that gets longer frame by frame

- **WHEN** a screen makes a bar longer in each of five frames after it loads
- **THEN** its first picture shows the bar at its full length

#### Scenario: A word in the first round

- **WHEN** a screen writes a word 5,500 ms after it loads
- **THEN** its first picture holds that word

#### Scenario: A word after a round without a change

- **WHEN** a screen writes a word 8 seconds after it loads, and changes nothing before
- **THEN** its first picture does not hold that word

#### Scenario: A mark that goes when its animation ended

- **WHEN** a script, 5,200 ms after the load, fades a mark out over 10 seconds and takes it out of the page when that animation ended
- **THEN** the first picture shows no mark

#### Scenario: A counter without end

- **WHEN** a screen writes a higher number every 50 ms without end
- **THEN** its first picture is taken after ten rounds, and holds the same number in two runs

### Requirement: A look that grows is drawn as high as its content

In a look that grows, the tool SHALL draw a screen at the lowest height at which its content ends in the window, among the height of the look and that height with whole steps added, and 16,384 pixels at most. The content ends in the window when the screen is not higher than the window, as for a screen that cannot be compared, and no text and no element without child elements that the page displays, whether a box cuts it off or not, ends below the window. One that ends as far below the window after a step as before it goes with the window, and is not counted. After each change of the height the page SHALL rest anew before it is measured or drawn. The first load of a screen SHALL open the page at the height of the look, and each later load of the screen in that look at the height that the load before it found, and make it higher from there where the content asks for it. A screen whose content ends in the window at none of these heights SHALL be named as not compared in that look, as one that is higher than the height of the look.

#### Scenario: A list that a box hides

- **WHEN** a screen draws a box as high as the window that hides what overflows, with a list of 2,000 pixels in it, and the look is 768 pixels high and grows by 512
- **THEN** its picture is 2,304 pixels high and shows the last line of the list

#### Scenario: A list in a box that scrolls

- **WHEN** the box of such a screen scrolls what overflows
- **THEN** its picture is 2,304 pixels high and shows the last line of the list

#### Scenario: A screen that fits

- **WHEN** a screen draws a box as high as the window with a text of 300 pixels in it, and the look is 768 pixels high and grows by 512
- **THEN** its picture shows the box 768 pixels high

#### Scenario: A sheet that waits below the window

- **WHEN** a screen holds a sheet with a text that stands below the foot of the window, whatever the height of the window is, and nothing else of it ends below the window
- **THEN** its picture is as high as the look

#### Scenario: A screen higher than the highest window

- **WHEN** a screen draws a list of 20,000 pixels in a box as high as the window in a look that grows, and a word of it changes in a second look in which the list is 500 pixels high
- **THEN** it is named as not compared in the first look, with the reason of a screen that is too high, and the change is told in the second

#### Scenario: A look alone that needs more

- **WHEN** the list of a screen is 600 pixels high at 1440 and 1,500 at 360, and both looks are 768 pixels high and grow by 512
- **THEN** its picture is 768 pixels high at 1440 and 1,792 at 360

#### Scenario: A word that follows the height

- **WHEN** a screen with a list of 2,000 pixels writes the height of its window into a word 60 ms after that height changed
- **THEN** its picture holds the word 2304

#### Scenario: A page that is higher than the window

- **WHEN** the document of a screen is 2,000 pixels high and no box of it is as high as the window, and the look is 768 pixels high and grows by 512
- **THEN** its picture is 2,304 pixels high

#### Scenario: A picture below the window

- **WHEN** a box as high as the window hides what overflows and holds no text and an `img` that ends at 1,500 pixels, and the look is 768 pixels high and grows by 512
- **THEN** the picture of the screen is 1,792 pixels high and shows the whole `img`

#### Scenario: A list that gets longer after the height changed

- **WHEN** a screen holds a list of 2,000 pixels in a box as high as the window that hides what overflows, and adds 500 pixels of lines to it 60 ms after its height changed for the first time
- **THEN** its picture is 2,816 pixels high and shows the last line

#### Scenario: A panel that is closed

- **WHEN** a screen holds, 900 pixels below its top, a panel whose height is 0 and that hides a text of 400 pixels, and the look is 768 pixels high and grows by 512
- **THEN** its picture is 1,792 pixels high

#### Scenario: The height at a second load

- **WHEN** a screen with a list of 2,000 pixels writes the height that its window has as it loads, and a word of it changes
- **THEN** the picture of its second load holds the word 2304

### Requirement: The height of a page stays while it is hovered

From its picture at rest to its last hover, the tool SHALL NOT change the height of a page.

#### Scenario: A menu under the pointer that ends below the window

- **WHEN** a link of a screen shows under the pointer a menu that ends below the window, in a look that grows
- **THEN** its picture under the pointer is as high as its picture at rest

### Requirement: Both builds of a screen are drawn at one height

In a look that grows, the pictures of the two builds that are held against each other SHALL be taken at one height, the higher of the two that the builds need at that load.

#### Scenario: A list that is longer in the build after

- **WHEN** a screen holds a list that ends at 700 pixels in the build before and at 1,100 in the build after, and a line at the foot of the window, in a look that is 768 pixels high and grows by 512
- **THEN** both pictures are 1,280 pixels high, and the change holds the lines that the list got and no part at the foot of the window

#### Scenario: A screen in one build alone

- **WHEN** a screen with a list of 2,000 pixels stands in the build after alone, in such a look
- **THEN** its picture is 2,304 pixels high

#### Scenario: A list that is longer at the second load

- **WHEN** the list of a screen ends at 700 pixels in the build before at each load, and in the build after at 1,100 pixels at the first load and at 1,700 at each later one
- **THEN** both pictures of the second load are 1,792 pixels high
