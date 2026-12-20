# materials

## Purpose

`materials.json` is what an agent reads to judge a change, and takes pictures and places from to tell a person about it. It holds facts, each of which stands on a screen, in a style or in the request.

## Requirements

### Requirement: The materials hold each change with its pages and its pictures

`materials.json` SHALL hold each change with its number; its look; the number of its screens and of its places; each page that shows it, which is the screens of one path, with the path, one whole address, the titles of the page before and after, the scenes and the number of its screens; the paths of a cut before and a cut after; the paths of the whole pictures before and after; and the address and the scene of the screen that these four show. A path of a file SHALL start at the folder of `materials.json`. A title that differs alone is no change, since no screen shows it.

#### Scenario: A change of two pages

- **WHEN** a word changes that `/list` draws at `?page=1` and `?page=2` and `/about` once, in one look, and the title of `/about` changes too
- **THEN** one change is told with the name of the look, 3 screens and both pages, `/list` with 2 screens and one of its addresses and `/about` with 1, each with its scenes and its titles, of which those of `/about` differ, and with the address and the scene of the screen that the pictures show

#### Scenario: The paths of the files

- **WHEN** the folder of a run with a change is moved to another place
- **THEN** each path that `materials.json` holds leads from that folder to a file that is there

#### Scenario: What the file holds beside facts

- **WHEN** the file of a run with a change is read
- **THEN** each text in it is a name of a part, a text, a title or a tag of a screen, a style, an address, a word of the request, a path, a version, a time, or one of the reasons and kinds that the specs name

### Requirement: The same builds give a change the same number

The changes SHALL have the numbers from 1 on: those on the most screens first, then in the order of the looks, then of the screens in the request, then from the top of the screen and from its left. The name of a cut SHALL begin with the number of its change.

#### Scenario: Changes on as many screens and on fewer

- **WHEN** one change stands on 2 screens, and two stand on 1 each, of which the request names one later
- **THEN** their numbers are 1, 2 and 3 in this order at each of two runs, and the names of the cuts of each begin with its number

### Requirement: A cut shows the changed part with what stands around it

The two cuts of a change SHALL be cut at one place of both pictures, which holds the changed part with 48 pixels on each side, as far as the larger of the two pictures goes, and is at most 700 pixels high. Where a picture does not reach, its cut SHALL be transparent. The change SHALL hold that place, and say whether the cuts hold the whole part.

#### Scenario: A small part and a high one

- **WHEN** a word of 100 by 24 pixels in the middle of a screen changes, and on another each line of a list that is 1,500 pixels high
- **THEN** the cuts of the word hold it with 48 pixels or more on each side and are told as holding the whole part, and the cuts of the list are 700 pixels high, start 48 above it, and are told as not holding it

#### Scenario: A part at the edge

- **WHEN** a part changes that begins 10 pixels from the left edge and the top edge
- **THEN** its cuts begin at both edges

#### Scenario: A part below the end of the screen before

- **WHEN** a screen becomes 300 pixels higher, and shows a box there
- **THEN** both cuts have the same size, that after shows the box, and that before is transparent below the end of its picture

### Requirement: The materials hold how the elements differ

For each screen with a change, the tool SHALL pair the elements that are laid out in both builds, and `materials.json` SHALL hold each difference once with its kind, the values before and after, the number of the elements that show it, the pages, the looks and the scenes, and up to four elements of each tag by tag, text and the heading above it. The kinds are `new`, `gone`, `text`, `style`, `size`, `overflow` and `lines`. The text of a field is its value, or its placeholder when it has none. An element that only moved has no difference.

#### Scenario: One class on many screens

- **WHEN** a class that 6 paragraphs of `/list` under the heading `Goods`, 2 of `/about` and one button there hold takes another size of text, in two looks and two scenes
- **THEN** one difference of the kind `style` holds `font-size` with both values, the number of the elements, both pages, looks and scenes, and by name 4 of the paragraphs and the button, those of `/list` with the heading `Goods`

#### Scenario: A text, a new element and one that is gone

- **WHEN** one paragraph takes another word, a button is added and a line is taken out
- **THEN** a `text` with both texts, a `new` and a `gone` are told, and no difference of the elements beside them

#### Scenario: A field

- **WHEN** the placeholder of an empty field changes, and the value of another
- **THEN** a `text` is told of each

#### Scenario: A size with no other difference

- **WHEN** a picture becomes 20 pixels wider and no style or text of it differs
- **THEN** its `size` is told before and after

#### Scenario: An element that moved

- **WHEN** a style moves a button 40 pixels to the right by the gap of the element around it
- **THEN** the gap is told, and no difference of the button

### Requirement: A difference is told of the element that it comes from

A style that an element takes over from the one above it with the same change SHALL be told of the one above alone, and a size only of an element in which no other difference stands.

#### Scenario: A color that is taken over

- **WHEN** the color of a section changes and the ten lines in it take it over
- **THEN** it is told of the section, with 1 element

#### Scenario: A gap

- **WHEN** the gap between a heading and the list under it goes from 8 to 12 pixels
- **THEN** `row-gap` is told with `8px` and `12px` of the element that holds both, and no size of it or of one around it

### Requirement: What has no elements of its own is compared by its picture alone

The tool SHALL read no element inside an `svg`, a frame or a shadow root, and no text that a style sheet writes. A change there is told with its cuts and without a difference.

#### Scenario: Each of the four

- **WHEN** a color changes inside an `svg`, a word inside a frame, one inside a shadow root, and one that a style sheet writes before a paragraph, and the color of a text
- **THEN** five changes are told with their cuts, and the color of the text is the one difference

### Requirement: The materials tell what is wider than its place

An element overflows by the pixels by which its content is wider than its box, or by which it stands out of the element around it on the left or on the right, whichever is more. One pixel counts as none, and the content of an element that holds one that overflows is not measured, so that the innermost is told. `materials.json` SHALL tell an `overflow` that is another one than before, with both numbers. An element that is new, and each element of a screen that is new, counts as one that did not overflow. The height is not measured.

#### Scenario: A new button that does not fit

- **WHEN** a button is added that stands 41 pixels out of its card on the right, and in a second run on the left
- **THEN** each run tells an `overflow` from 0 to 41 of the button, and none of the card

#### Scenario: What was so before, and what is so no more

- **WHEN** a text is 41 pixels wider than its box in both builds and takes another color, and another that was 12 pixels wider fits after the change
- **THEN** the color of the first is told and no `overflow` of it, and an `overflow` from 12 to 0 of the second

#### Scenario: One pixel

- **WHEN** a text becomes one pixel wider than its box, and another two
- **THEN** an `overflow` from 0 to 2 is told of the second, and none of the first

#### Scenario: A text that is higher than its box

- **WHEN** a text takes another size and stands 20 pixels out of its box at the foot alone
- **THEN** its size of text is told, and no `overflow`

#### Scenario: A new screen

- **WHEN** a screen that stands in the build after alone has an amount that stands 41 pixels out of its card in one of two looks
- **THEN** the `overflow` is told of that screen with that look

### Requirement: The materials tell which text broke into short lines

The lines of a text are broken when they are three or more and hold at most 2 characters each on average, counted with all that stands in a line with the text. `materials.json` SHALL tell `lines` of a text that is broken after and was not before, with the number of its characters and of its lines. An element that is new, and each element of a screen that is new, counts as one that was not broken.

#### Scenario: A text at the bound

- **WHEN** a text of 6 characters and one of 7 each take three lines where they took one, one of 4 takes two, and a paragraph takes three lines that the bold words in it fill
- **THEN** `lines` is told of the first alone, with 6 characters and 3 lines

#### Scenario: What was broken before

- **WHEN** a text is broken in both builds, and takes another color
- **THEN** its color is told, and no `lines`

#### Scenario: A new button and a new screen

- **WHEN** a button with 5 characters in 5 lines is added, and a screen that stands in the build after alone shows such a button
- **THEN** `lines` is told of both, with 5 characters and 5 lines

### Requirement: A change holds the differences that explain its part

Each change SHALL name the differences of the elements whose box before or after meets its part, each with the place of the element before and after; an element that is new has no place before, and one that is gone none after. The change SHALL name the screens on which no difference counts for its part. Two kinds of differences do not count for a part:

- a difference of the layout, the size or the overflow of an element that holds others, for a part that lies in its box or reaches up to 24 pixels out of it, since it only moves what the element holds. A difference of the layout does count where it moved something: where an element inside stands at another place or in another size than before that shows a text or holds no other
- a difference of the color of the text or of its type, for an element that shows no text

#### Scenario: Two changes on one screen

- **WHEN** the gap under a heading changes at the top of a screen, and the color of a line at its foot
- **THEN** the change of the heading names the gap with the place of its element, the change of the line names the color, and neither names the other

#### Scenario: An element that is new and one that is gone

- **WHEN** a button is added at one place and a line taken out at another
- **THEN** the change of the button holds a place after and none before, and that of the line a place before and none after

#### Scenario: A picture that was replaced

- **WHEN** a picture is replaced by another of the same size inside a section that takes another padding and another overflow at its foot, where nothing moves the picture
- **THEN** the change of the picture names no difference, and its screen as one on which none counts

#### Scenario: A part that reaches out of a section

- **WHEN** a section takes another width, and one changed part reaches 24 pixels out of it and another 25
- **THEN** the width counts for the second part alone

#### Scenario: A layout that moved one of two parts

- **WHEN** the padding of a section changes and moves one line in it, and not a second line in it that is placed on its own
- **THEN** the padding counts for a part at the first line, before and after, and not for one at the second

#### Scenario: Colors of an element without a text

- **WHEN** a card that shows no text of its own takes another background, and one beside it another color of text that nothing in it takes over, while a picture in it is replaced
- **THEN** the background counts for the change of the first card, and the color of text for none

#### Scenario: A difference on one of two screens

- **WHEN** a part looks the same on two screens before and after, and an element in it differs on the first alone
- **THEN** the change names the second screen alone as one on which none counts

### Requirement: A change holds the place of each word that changed

For each text that differs in its part, a change SHALL hold the text before and after, and for each side the places of the words that the other side does not have at that point. Each place in `materials.json` SHALL be one on the whole picture, so that a word that the cut does not reach has one too. A word that stayed SHALL have no place. Words of one line that stand next to each other SHALL have one place together, and a word that stands in two lines one in each. The place of a word of a field is that of the field.

#### Scenario: One word of a sentence

- **WHEN** `행사나 새 상품 알리기` becomes `행사나 새 제품 알리기`
- **THEN** the change holds both sentences, one place before, at which the whole picture before shows `상품`, and one after, at which that after shows `제품`

#### Scenario: Words that were added

- **WHEN** `Tell` becomes `Tell them now`
- **THEN** the change holds no place before, and one after that holds `them now`

#### Scenario: A word that breaks at the end of a line

- **WHEN** a word is added that begins in one line and ends in the next
- **THEN** the change holds two places after, one in each line

#### Scenario: A word below the end of the cut

- **WHEN** a part is 1,500 pixels high, and a word of it changes 900 pixels below its top
- **THEN** the change holds the place of the word on the whole picture, below that of the cut

### Requirement: The materials gather the words that changed

`materials.json` SHALL hold once each pair of words that became each other, each word that was added and each that was taken out with no other in its place, with the number of the texts in which it happened, the pages and the numbers of the changes that show it. A text counts once for each page, in however many screens and looks the page draws it.

#### Scenario: One word in many places

- **WHEN** `상품` becomes `제품` in three texts of `/list`, which stands in the request with two addresses and two looks, and in one of `/about`
- **THEN** the pair is told once, with 4 texts, both pages and the number of each change that shows one

#### Scenario: A word that was added and taken out

- **WHEN** `free` is added to twelve texts and taken out of two others
- **THEN** it is told once as added with 12 texts and once as taken out with 2, each with its pages and the numbers of its changes

### Requirement: A word is the same with another ending

Words that differ only in the signs at their ends SHALL count as the same word when words are gathered, and so SHALL Korean words that differ only in their particle: 은, 는, 이, 가, 을, 를, 과, 와, 의, 에, 에서, 로, 으로, 도 and 만. A particle is taken off only where both words of a pair end in one of the same use, and the texts stay whole.

#### Scenario: Words with a particle and with a sign

- **WHEN** `상품을` becomes `제품을` in one text, `상품은` becomes `제품은` in another, `상품` becomes `제품` in a third, `상품.` becomes `제품.` in a fourth and `사과를` becomes `귤을` in a fifth
- **THEN** the pair `상품` and `제품` is told once with 4 texts, and the pair `사과` and `귤` once

#### Scenario: Each particle

- **WHEN** `상품` becomes `제품` in one text for each particle of the list
- **THEN** the pair `상품` and `제품` is told once, with as many texts as the list has particles

#### Scenario: A word that ends like a particle

- **WHEN** `아이` becomes `어른`
- **THEN** the pair `아이` and `어른` is told

### Requirement: The materials name the screens that are new or gone

`materials.json` SHALL hold each screen that stands in one build alone as `new` or `gone`, with its title, its address with its scene, and its whole picture in each look. Screens that look the same in each look SHALL stand there once with the list of their addresses, each with its scene.

#### Scenario: A new screen and one that is gone

- **WHEN** the request names one screen in the build after alone and one in the build before alone
- **THEN** the first is told as new and the second as gone, each with its title, its address, its scene and a picture for each look

#### Scenario: Screens that look the same

- **WHEN** one new address looks the same in two scenes, and two others look the same at 1440 and not at 360
- **THEN** the first stands there once with its address in both scenes, and the other two once each

### Requirement: The materials say what was compared

`materials.json` SHALL hold a `version`, which is 1; the versions of the tool and of the engine; the time at which the run began; the origins and the looks of the request; the number of the screens that were compared; each screen that was not, with its reason; each screen that ended at another address than the one of the request, with that address; each part that differs at each load; and the number of the files in `cuts` and in `pictures` with the sum of their bytes. No picture SHALL be in the folder that `materials.json` does not name.

#### Scenario: The counts

- **WHEN** a run compares 5 screens, of which 2 changed, and names 1 as not compared
- **THEN** the file holds 5, the one screen with its reason, the version 1, both versions, the time, both origins, the looks, and the counts and the bytes that the folder has, and each file of the folder is named in it

#### Scenario: Screens that lead to a sign-in

- **WHEN** both builds send one address on to `/sign-in`, and the build after alone sends a second one there
- **THEN** both are compared, and told with `/sign-in` as the address at which they ended, the first in both builds and the second in the build after

### Requirement: A change says in which state of the screen it shows

Each change of `materials.json` SHALL hold its state, `rest` or `hover`. A change with the state `hover` SHALL hold the element under the pointer, with its tag, its text and its place on the screen that the pictures show, and its cuts and its pictures SHALL show that screen under the pointer in both builds. A change at rest and a change under the pointer are never one change. Changes under the pointer are one change when their look is the same and their points, counted from the upper left corner of the element, are the same.

#### Scenario: A change at rest

- **WHEN** a word changes between the builds
- **THEN** the change holds the state `rest` and no element under the pointer

#### Scenario: A change under the pointer

- **WHEN** a link with the text `More` takes blue under the pointer in the build before and red in the build after
- **THEN** the change holds the state `hover`, the tag `a`, the text `More` and the place of the link, its cut before and its whole picture before show the link in blue, and its cut after and its whole picture after show it in red

#### Scenario: The same points at rest and under the pointer

- **WHEN** one screen changes the color of a box at rest, and another screen changes the same points under the pointer alone
- **THEN** two changes are told

#### Scenario: One link at two places

- **WHEN** two screens hold the same link, on the second 100 pixels lower, and it differs under the pointer between the builds on both in the same way
- **THEN** one change is told with 2 screens, and its element holds the place of the link on the screen that the pictures show

### Requirement: The materials hold the hovers that are compared with nothing

`materials.json` SHALL hold the part `hovers`: for `compare`, the hovers of the build after that are compared with nothing, and for `hovers`, each kind of element that the pointer was moved over. A hover holds its number, its look, its screens and its pages as a change holds them, the element with its tag, its text and its place, the paths of a cut at rest and a cut under the pointer and of the two whole pictures, the values of the element that differ between the two states, and whether the pointer changes any point. Hovers are one hover when their look, the kind of their element and the points that the pointer changes, counted from the upper left corner of the element, are the same.

#### Scenario: A link that changes its color

- **WHEN** `hovers` draws the screen `/list` in the look `wide` with a link `More` whose color is black at rest and blue under the pointer
- **THEN** the hover holds the number 1, the look `wide`, 1 screen and the page `/list`, the tag `a`, the text `More` and the place of the link, the paths of the two cuts and of the two whole pictures, each of which leads to a file, the color with both values, and that the pointer changes points

#### Scenario: A button that does not answer

- **WHEN** `hovers` draws a screen with a button that looks the same under the pointer
- **THEN** the hover holds the button and says that the pointer changes no point

#### Scenario: A layer that a style sheet draws

- **WHEN** `hovers` draws a link over which a `::before` draws a layer under the pointer, and no value of the link itself differs
- **THEN** the hover holds no value and says that the pointer changes points

#### Scenario: One kind on two screens

- **WHEN** `hovers` draws two screens that hold the same link, which takes blue under the pointer on both, and a third on which it takes red
- **THEN** two hovers are told, one with 2 screens and one with 1

#### Scenario: A button that the build after adds

- **WHEN** `compare` is run with `"hover": true` on a screen to which the build after adds a button that takes another color under the pointer
- **THEN** `hovers` holds the button with its two cuts, and holds no element that has a pair

### Requirement: The materials name the elements that were not hovered

The part `notHovered` of `materials.json` SHALL hold each element that was named as not hovered, with its tag, its text, its look, the reason, for `compare` the build, its screens and its pages as a change holds them, and one of its screens with the place of the element on it. Elements that were not hovered are one when their look, their reason, their build, their tag, their text and the width and the height of their box are the same, on one screen as on several, and a screen that holds several of them is counted once.

#### Scenario: An element that was not hovered

- **WHEN** `hovers` draws the screen `/list` on which a layer covers the middle of a link
- **THEN** `notHovered` holds the link with its tag, its text, its look, the reason `covered`, 1 screen, the page `/list`, the screen `/list` with the place of the link on it, and no build

#### Scenario: One covered link on two screens

- **WHEN** `hovers` draws two screens that hold the same covered link, on the second 100 pixels lower
- **THEN** `notHovered` holds one element with 2 screens, each of its two pages holds its path, one whole address, its title, its scenes and 1 screen, and its place is that of the link on the screen that it names

#### Scenario: Two covered links of one screen that differ in their color alone

- **WHEN** `hovers` draws one screen that holds two covered links with the same text and the same size, one black and one red
- **THEN** `notHovered` holds one element with 1 screen and the place of one of the two links

#### Scenario: Covered elements with another tag or another height

- **WHEN** `hovers` draws a screen with a covered link, a covered button with the same text and the same size, and a covered link with the same text that is twice as high
- **THEN** `notHovered` holds three elements

#### Scenario: One link covered in another build on a second screen

- **WHEN** `compare` is run with `"hover": true` on two screens that hold the same link, covered in the build before alone on the first and in the build after alone on the second
- **THEN** `notHovered` holds two elements, one with the build `before` and one with the build `after`, and each of their pages holds the titles of the page before and after

#### Scenario: Two covered links with another text

- **WHEN** `hovers` draws two screens that each hold a covered link of the same size, with the text `More` on the first and `Less` on the second
- **THEN** `notHovered` holds two elements, each with 1 screen

#### Scenario: One link in two looks, for two reasons and with two sizes

- **WHEN** `hovers` draws in two looks a screen with a covered link, a second screen on which a link with the same text is left on a page that a hover changed, and a third on which a covered link with the same text is twice as wide
- **THEN** `notHovered` holds six elements: in each of the two looks the covered link of the first screen, the link with the reason `page changed` and the wider link

#### Scenario: An element covered in one build

- **WHEN** `compare` is run with `"hover": true` on a screen whose link is covered in the build before alone
- **THEN** `notHovered` holds the link with the build `before`

### Requirement: The same builds give a hover the same number and the same files

The hovers of `materials.json` SHALL have the numbers from 1 on without a gap, in the order of the screens in the request, then of the looks, then of the page. The name of each cut and of each whole picture of a hover SHALL hold its number. Two runs of one request on builds that answer the same SHALL write the same `materials.json`, apart from the time at which the run began, and the same bytes into each file of the folder, in whatever order and on however many threads the pictures of the run are read and written. The bytes of a cut and of a whole picture SHALL depend on its points alone.

#### Scenario: Hovers on three screens

- **WHEN** `hovers` draws three screens in one look, of which the first holds a button and after it a link that answer the pointer, the second the link of the first and after it a link of another kind, and the third a `summary` that answers the pointer
- **THEN** the hover of the button has the number 1, that of the link of the first screen 2, that of the other link 3 and that of the `summary` 4, and the names of the cuts and of the whole pictures of each hold its number

#### Scenario: Hovers in two looks

- **WHEN** `hovers` draws two screens in two looks without a touch screen, and each screen holds one link of a kind of its own that answers the pointer
- **THEN** the hovers of the first screen have the numbers 1 and 2 in the order of the looks, and those of the second 3 and 4

#### Scenario: Two runs of a request with many hovers

- **WHEN** `hovers` is run twice on a request of twelve screens that hold forty kinds of elements between them
- **THEN** the two folders hold files of the same names with the same bytes, and their `materials.json` differ in the time of the run alone

#### Scenario: Two runs of a comparison under the pointer

- **WHEN** `compare` is run twice with `"hover": true` on twelve screens of which four differ under the pointer and two hold an element that the build after adds
- **THEN** the two folders hold files of the same names with the same bytes, and their `materials.json` differ in the time of the run alone

#### Scenario: The pictures written on one thread and on eight

- **WHEN** the materials of one run of twelve screens with forty hovers are written once on one thread and once on eight
- **THEN** the two folders hold files of the same names with the same bytes and the same `materials.json`

#### Scenario: Pages of colored boxes whose files are kept

- **WHEN** `hovers` and `compare` draw the pages of colored boxes without text that are kept with the tests
- **THEN** each cut and each whole picture has the hash that is kept with the tests, which is that of the file that the tool wrote before its writer worked in a batch
