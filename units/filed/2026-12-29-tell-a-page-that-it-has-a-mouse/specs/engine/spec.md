## ADDED Requirements

### Requirement: A page is told that the computer has a mouse

A page of the engine, and each frame of it, SHALL be told that the computer has a mouse and no touch screen, whatever the system is and whatever is connected to the computer. A page in a look with a touch screen, and one for which a message of the caller of the lent engine turns a touch screen on, SHALL be told of the touch screen and of no mouse. This holds for `compare`, `hovers` and the lent engine.

#### Scenario: A look with a mouse and one with a touch screen

- **WHEN** `compare` draws a screen in a look without a touch screen and in one with it, on macOS and on a Linux without a mouse, and the screen writes which of `(hover: hover)`, `(any-hover: hover)`, `(pointer: fine)`, `(any-pointer: fine)`, `(pointer: coarse)` and `(any-pointer: coarse)` hold
- **THEN** the first four hold in the first look, and the last two in the second

#### Scenario: A style for a mouse alone

- **WHEN** `hovers` draws a link that takes another color inside `@media (hover: hover)` alone, on both systems
- **THEN** the link is drawn in that color under the pointer

#### Scenario: A page of the lent engine and its frame

- **WHEN** a page of the lent engine and a frame of another site in it write which of those six hold, on both systems
- **THEN** in each of the two the first four hold and the last two do not

#### Scenario: A touch screen that a message turns on

- **WHEN** a message turns on the emulation of a touch screen for a page of the lent engine, and the page writes which of those six hold
- **THEN** the last two hold and the first four do not

#### Scenario: The engine of each call

- **WHEN** the engine is started for `compare`, for `hovers` and for the lent engine
- **THEN** it is given the same setting of the pointer
