## ADDED Requirements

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

## MODIFIED Requirements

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
