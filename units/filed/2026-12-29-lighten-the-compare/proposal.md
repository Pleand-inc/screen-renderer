# Proposal

## Why

Measured on 2026-12-29 on a Mac with 10 cores and 24 GB of memory that other programs kept busy, at a load average of 180 to 280:

- `compare` and `hovers` start one engine for each core of the computer, whatever else runs on it. Three engines on a page with a table of 200 rows took 2.3 GB, so ten take about 8 GB of a computer that has little left.
- Each of six runs of `compare` that had drawn its screens ended with the status 1 and `cannot be cleared: an engine that was started for it still runs`. The run tells the engine to end and kills it 2 seconds later. An engine that is killed on its way to its end left its process for the network behind. That process holds the lock of the run, so the run waits 20 seconds for it and fails, and the process goes on after the run.

The spec `command` promises that no process goes on. Its test looks for processes by the folder of the profile, which the process for the network does not name, so the test did not see it.

## What Changes

- **A run draws with as many engines as the computer has room for when it starts**: one for each idle core and for each GB of free memory, whichever is less, and no more than the cores that the run may use. On an idle computer with the memory for it that is one for each core, as now.
- **At least two engines are started where the memory holds them**, also when no core is idle, and one where it does not or where the computer cannot be read.
- **A run says when there is room for fewer engines than cores**, on its standard error, with the memory and the cores that were free.
- **A run ends its engines without waiting for them to end by themselves**, as `engine` does. None of their processes goes on, and a run that has drawn its screens does not fail for one.

What this gives up:

- On a busy computer a run takes longer than with one engine for each core, where the engines would have got the time of the processor.
- The number is set when the run starts. A computer that gets idle or busy during the run changes nothing.
- The memory is that of the computer. The limit of a container is not read.

## Impact

- The spec `command`: one new requirement, and one that changes.
- `src/lib.rs`, `src/engine/pipe.rs`, `src/page/mod.rs`, a new module `src/room.rs`, and `README.md`.
- One new dependency, `sysinfo`, which reads the memory and the use of the cores on macOS and on Linux.
