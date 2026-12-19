## ADDED Requirements

### Requirement: The pointer is moved over each kind of element that can be pressed

An element can be pressed when it is an `a` with `href`, a `button`, an `input`, a `select`, a `textarea`, a `summary` or a `label`; when its role is `button`, `link`, `tab`, `menuitem`, `option`, `checkbox`, `radio` or `switch`; when it holds `tabindex` of 0 or more; or when its pointer is `pointer` and that of its parent is not. An element that is disabled, or whose box is empty, cannot. Elements of one screen in one look that have the same tag, the same value of each style that the materials tell of an element, and the same width and height at rest are one kind, whatever they show under the pointer. The tool SHALL move the pointer to the middle of the box of the first element of each kind, in the order of the page, and over no other.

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

### Requirement: A picture under the pointer is taken when the page rests again

After the pointer is moved, the picture SHALL be taken when the page rests, or 5 seconds after the move when it does not, with each animation at its end, as a first picture is. The pictures at rest of a screen SHALL be taken with the pointer over no element.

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

### Requirement: Each hover starts from the page at rest

After the picture under the pointer, the tool SHALL move the pointer off the page and take a picture when the page rests. When that picture differs from the picture at rest of that page, the first element of each kind of that page in that look that was not hovered yet SHALL be named as not hovered, with the reason `page changed`, and the pointer is moved over none of them. No other element of a kind is named.

#### Scenario: A menu that stays

- **WHEN** the pointer over the first of three kinds of a screen, each of two elements, opens a menu that stays when the pointer leaves
- **THEN** the hover of the first kind is drawn, the first element of each of the two other kinds is named as not hovered with the reason `page changed`, and no second element of a kind is named

#### Scenario: A layer that goes with the pointer

- **WHEN** each of three kinds of a screen shows a layer under the pointer that goes when the pointer leaves
- **THEN** three hovers are drawn, and none shows the layer of another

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

For a screen that asks for its hovers, the tool SHALL load both builds once more than for the comparison at rest, and pair the elements of the two as it pairs them for the differences. Two pairs are of one kind when their elements are of one kind in the build before and of one kind in the build after, and the pointer is moved over the first pair of each kind, in both builds. What the pointer changes is the points of the picture under the pointer that differ from the picture at rest of the same page, counted from the upper left corner of the element. A hover differs when what the pointer changes in one build differs from what it changes in the other, by the rule of a changed part. Of the elements of the build after that can be pressed and have no pair, the first of each kind SHALL be drawn at rest and under the pointer and compared with nothing.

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
