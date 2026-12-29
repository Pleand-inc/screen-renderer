# Design

## Context

- `carried_out_in` of `src/lib.rs` sets the number of the lanes, each with an engine of its own, and of the threads that cut the pictures to `thread::available_parallelism()`. The unit `2026-12-21-a-shorter-compare` raised it from four for the time of a run on an idle computer: 635 s with ten where eight took 678 s.
- `Engine::end` of `src/engine/pipe.rs` closes the pipe of the engine, waits 2 seconds and kills it. `lend` of `src/lending.rs` kills its engine at once.
- Each process of an engine holds the lock of the run through its standard error. `Unfinished::discard` waits 20 seconds for that lock and fails the run after them.
- The level of design that this change touches is the code: one module that says how many engines there is room for, and one way to end an engine.

Measured on 2026-12-29 with chrome-headless-shell 159.0.8154.112 on a Mac with 10 cores and 24 GB, at a load average of 180 to 280:

| What | Result |
| --- | --- |
| The end of an engine whose pipe is closed, or that gets `Browser.close` | 10.1 s in each of two ends, no process left |
| The end of an engine whose pipe is closed and that is killed 2 s later | its process for the network was left in each of two ends |
| The end of an engine that is killed at once | 0.06 to 0.23 s in three ends, no process left |
| `compare` on one to four screens | 6 of 6 runs ended with 1 after they had drawn, and each left one or more processes for the network |
| How long a process that was left lived | the oldest was still there after 6 minutes and 48 seconds, when it was ended by hand |
| The memory of three engines on a page with a table of 200 rows, without what processes share counted twice | 2.3 GB |

## Decisions

### An engine is killed at once

- Reason: a run has read all that it needs when it ends an engine, and the profile is removed after it. Nothing is lost by a kill, and `engine` ends its engine so already.
- Rejected: to wait longer than 2 seconds. An engine took 10 seconds to end, and each run would wait for it.
- Rejected: to kill each process that the engine started. The tool would have to find them, and a kill at once left none.
- When the command itself is killed, its engines end by themselves at their closed pipe, as before.

### One engine for each idle core and each GB of free memory, whichever is less

- Reason for the cores: ten engines fill ten cores, as the unit `2026-12-21-a-shorter-compare` measured, so an engine takes about one.
- Reason for 1 GB: four engines took 3.4 GB on an app of 659 screens where each screen changed, as the unit `2026-12-19-compare-two-builds` measured, and three took 2.3 GB here.
- The idle cores are read over half a second at the start of the run, and not from the load average. Reason: the load average still holds the builds that a caller made a moment before the comparison.
- The memory that is free is the whole memory without what `sysinfo` tells as used. Reason: on macOS its available memory counts the active pages of other programs, and told 8 GB on a computer whose compressor held 12 GB.
- The threads that cut the pictures get the same number. Reason: each holds whole pictures.
- Rejected: four engines at most, as before. An idle computer would take longer, and four are still too many for one without memory.
- Rejected: a number that the caller gives. Each caller would have to read the computer.
- Rejected: a number that changes during the run. It needs lanes that start and stop, and the wish is met without it.

### No more engines than the cores that the run may use

- `thread::available_parallelism()` stays the upper limit. Reason: on Linux it follows a limit of the cores of a container, and the idle cores are those of the whole computer.
- The limit of the memory of a container is not read. Cost: a run in such a container can start more engines than its memory holds, as before.

### What cannot be read counts as none

- A run on a computer that tells neither its memory nor its cores goes on with one engine, and its line says that nothing was free.
- Reason: a comparison that takes longer is worth more than one that ends for want of a number.

### Two engines at least where the memory holds them

- Reason: a computer that several programs share is seldom idle, and one engine takes a run twice as long as two. Two engines take a fifth of the cores of a computer with ten.

### The number is read by the library, and a caller of the library can give the room

- `Comparison` and `Hovering` hold the room as an option, and a run reads the computer where it is left out. Reason: a test draws with a room that it sets.
- The command has no word for it.

## Risks

- The time of a run on a busy computer was not compared before and after the change.
- An engine on heavy pages can take more than 1 GB.

## Scenario review

Searched: 3 requirements with 10 scenarios. The run returned 18 clauses, 9 of them not shown or shown in part, and 5 behaviors.

Ended: 2026-12-29T06:14:42Z

Cut:

- The number of engines and the line that tells it were written as two requirements from the start, because each can hold without the other.
- "A computer with one core" stands beside "A computer without an idle core": the first shows that the two at least give way to the count of the cores.
- "Each end" keeps its name of the main spec. Its THEN was reworded: it names the processes that the engines started, and names no second, which a computer under load does not keep.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The number is set when the run starts | | "The engines of a run" counts the engines of the whole run |
| A GB is 1,000,000,000 bytes | | "A computer with little memory", with 3.1 GB |
| No more engines than screens | | "The engines of a run", with one screen |
| The cores of the computer are counted where the run may use fewer | "no more engines than the cores that the run may use" | "A run that may use fewer cores than are idle" |
| The memory or the use of the cores cannot be read | "What cannot be read SHALL count as none" | "A computer that cannot be read" |
| Room that the memory limits is told | | "Room that the memory limits" |
| The line is on the standard error, of `compare` and of `hovers` | | "The line of a run" |
| A run of fewer screens than cores says nothing | The requirement goes by the room, and the sentence of the proposal was changed to it | "Room for as many as the cores" |
| A run that ends with a failure, and one that gets SIGHUP | | "Each end" |
| A run waits for an engine that is slow to end | "without waiting for it to end by itself" | "An engine that does not end by itself" |
| The processes of an engine that a run gave up go on beside the next | "SHALL NOT run on beside the next" | "An engine that a run gave up" |

Asked:

- none

Dropped:

- none

Not searched: the scenarios and the words that this review added

## How it is tested

- The number of the engines and the line with values, without an engine.
- A run with a room for two counts the folders of its engines.
- "Each end" notes the engines and the processes that they started while the run draws, and waits for the end of each. On a Mac with an Intel processor, where an engine ends within 2 seconds, it passed with the code as it was too, so it shows the fault only where an engine is slow to end.
- For that the measure of the context was repeated with the change on the same Mac, at a load average of 250 to 270, with runs on one, three, four and four screens: each ended with 0 and left no process. Four screens took 17 and 19 seconds, and 39 before, 20 of them the wait for the lock. Each run started at most two engines and took 1.6 to 3.3 GB at most, in the sums that count twice what processes share.
