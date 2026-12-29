## ADDED Requirements

### Requirement: A run starts as many engines as the computer has room for

`compare` and `hovers` SHALL draw with one engine for each core that is idle when the run starts, where a part of a core counts as one and fewer than two count as two, but with no more engines than the cores that the run may use, and with no more than one for each whole GB, 1,000,000,000 bytes, of memory that no program uses then. What cannot be read SHALL count as none. A run SHALL start one engine where this gives none, and no more engines than the request has screens.

#### Scenario: An idle computer

- **WHEN** 9.4 of 10 cores are idle and 20 GB of memory are free
- **THEN** there is room for 10 engines

#### Scenario: A computer with a few idle cores

- **WHEN** 3.2 of 10 cores are idle and 20 GB of memory are free
- **THEN** there is room for 4 engines

#### Scenario: A computer without an idle core

- **WHEN** none of 10 cores is idle and 20 GB of memory are free
- **THEN** there is room for 2 engines

#### Scenario: A run that may use fewer cores than are idle

- **WHEN** 60 cores are idle, the run may use 2 of them, and 200 GB of memory are free
- **THEN** there is room for 2 engines

#### Scenario: A computer with one core

- **WHEN** the one core of the computer is not idle and 20 GB of memory are free
- **THEN** there is room for 1 engine

#### Scenario: A computer with little memory

- **WHEN** 9.4 of 10 cores are idle and 3.1 GB of memory are free
- **THEN** there is room for 3 engines

#### Scenario: A computer without the memory for one engine

- **WHEN** 9.4 of 10 cores are idle and 0.6 GB of memory are free
- **THEN** there is room for 1 engine

#### Scenario: A computer that cannot be read

- **WHEN** neither the memory nor the use of the cores can be read
- **THEN** there is room for 1 engine

#### Scenario: The engines of a run

- **WHEN** `compare` and `hovers` each draw four screens, and then one, on a computer that has room for 2 engines when the run starts
- **THEN** each starts two engines in all for the four, and one for the one

### Requirement: A run with room for fewer engines than cores says so

When a computer has room for fewer engines than the cores that a run may use, `compare` and `hovers` SHALL say on their standard error for how many it has room, how much memory is free and how many cores are idle. Otherwise they SHALL say nothing of it.

#### Scenario: Room that the cores limit

- **WHEN** 3.2 of 10 cores are idle and 20 GB of memory are free
- **THEN** the line names 4 engines, 10 cores, 3.2 idle cores and 20.0 GB

#### Scenario: Room that the memory limits

- **WHEN** 9.4 of 10 cores are idle and 3.1 GB of memory are free
- **THEN** the line names 3 engines, 10 cores, 9.4 idle cores and 3.1 GB

#### Scenario: Room for as many as the cores

- **WHEN** 9.4 of 10 cores are idle and 20 GB of memory are free
- **THEN** there is no line

#### Scenario: The line of a run

- **WHEN** `compare` and `hovers` are each run on as many screens as there are cores
- **THEN** the standard error of each names the number of the engines that it started when they were fewer than the cores, and holds no such line when they were as many

## MODIFIED Requirements

### Requirement: A run that ends leaves no process

When the command ends, is stopped by a signal or is killed, no process that it started SHALL run on, and none that its engines started. A run SHALL end an engine without waiting for it to end by itself, and the processes of an engine that it gave up SHALL NOT run on beside the next. A run that drew its screens SHALL NOT fail for an engine that is slow to end.

#### Scenario: Each end

- **WHEN** the command ends by itself after a comparison and after a failure, is stopped with SIGINT, SIGTERM and SIGHUP, and is killed with SIGKILL while it takes pictures
- **THEN** none of the engines that ran before the end and none of the processes that they had started runs on, and the run that compared ends with 0

#### Scenario: An engine that does not end by itself

- **WHEN** a run ends an engine that goes on when its pipe is closed
- **THEN** the engine has ended in less than 2 seconds

#### Scenario: An engine that a run gave up

- **WHEN** a page gives no picture at its first load, and the run loads it again in another engine
- **THEN** none of the processes of the first engine runs while the second draws
