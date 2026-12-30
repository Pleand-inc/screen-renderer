## MODIFIED Requirements

### Requirement: The messages pass as they are

Each line of the standard input of the call SHALL be given to the engine as one message, and each message of the engine SHALL be written as one line of the standard output, in the order in which it came, without waiting for another message or for the end of the input. The call SHALL change no byte of a message and write nothing else on its standard output. A line with the method `ScreenRenderer.keep` is a message to the tool: it is not given to the engine, the tool answers it with a line of its own, and the answers of the engine to what the tool asks for it are not written. Every other line, one that only holds that word included, is the engine's.

#### Scenario: A message and its answer

- **WHEN** a line asks the engine for its targets, with an id, and no other line follows
- **THEN** one line of the standard output holds the answer with that id while the input is open, and each line of the standard output is a message of the engine

#### Scenario: Messages in a row

- **WHEN** twenty lines ask the engine for its version, with the ids 1 to 20, written at once
- **THEN** the answers come in the order of the ids

#### Scenario: Messages that the engine sends by itself

- **WHEN** lines open a page, turn on the events of its life and send it to an address of a host that is reached
- **THEN** the standard output holds the events of the load, each a line, before the input is closed

#### Scenario: A message that is long

- **WHEN** a line asks a page for a picture of 1,440 by 4,000 pixels
- **THEN** the answer is one line that holds the whole picture

#### Scenario: Letters outside ASCII and escapes

- **WHEN** a line asks a page to give back a text that holds letters outside ASCII, written as they are and as escapes, an escaped line break and an escaped quote
- **THEN** the answer holds that text

#### Scenario: A line that is no message of the protocol

- **WHEN** a line holds text that is no JSON, and the next line is a message
- **THEN** the call does not end, and the message is answered

#### Scenario: Messages to the tool and to the engine

- **WHEN** lines keep a page, ask it to give back the text `ScreenRenderer.keep` with spaces and escapes in the line, and give the method `ScreenRenderer.other`
- **THEN** the engine is given the second and the third byte by byte and not the first, the second is answered with the text and the third with the refusal of the engine, and the first is answered once, by the tool
