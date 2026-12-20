## MODIFIED Requirements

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

After an element is hovered, the tool SHALL put each animation at its end, as for a first picture, wait for one frame of the page, and wait for each request that the page began since the hover, until it ends or 5 seconds passed, and then for one more frame. It SHALL wait for nothing else before it reads the page or takes a picture of it, and it SHALL wait in the same way after it ended a hover. The pictures at rest of a screen SHALL be taken with no element hovered.

#### Scenario: A color that changes over 300 ms

- **WHEN** a link changes its color under the pointer with a transition of 300 ms
- **THEN** its picture under the pointer shows the color at the end of the transition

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

- **WHEN** a script draws a layer one second after `pointerenter`, with a timer and without a request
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

### Requirement: What the pointer changes is compared between the two builds

For a screen that asks for its hovers, the tool SHALL load both builds once more than for the comparison at rest, and pair the elements of the two as it pairs them for the differences. Two pairs are of one kind when their elements are of one kind in the build before and of one kind in the build after, and the pointer is moved over the first pair of each kind, in both builds. For a pair whose hover is drawn, what the pointer changes is the points of the picture under the pointer that differ from the picture at rest of the same page, counted from the upper left corner of the element, and the hover differs when what the pointer changes in one build differs from what it changes in the other, by the rule of a changed part. Of the elements of the build after that can be pressed and have no pair, the first of each kind SHALL be drawn at rest and under the pointer and compared with nothing.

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

#### Scenario: Two pairs of one kind

- **WHEN** two links are of one kind in both builds, and the second takes another color under the pointer in the build after alone
- **THEN** no change with the state `hover` is told

## ADDED Requirements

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

## RENAMED Requirements

- FROM: `### Requirement: A picture under the pointer is taken when the page rests again`
- TO: `### Requirement: What a hover shows is taken at the end of each animation`
