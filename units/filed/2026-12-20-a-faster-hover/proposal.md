# Proposal

## Why

A hover costs the tool far more than the pointer does, and most of the cost is work on pictures that is done more often than it is needed. Measured on 2026-12-20 on 46 screens whose pages are 16,384 points high:

- `hovers`, 143 hovers, 75.6 s: the writer of the materials takes 48.8 s of it. For each hover it reads both whole pictures again and encodes them again, on one thread.
- `compare` with `"hover": true` on each screen, 488 hovers, 174.3 s, and 26.3 s without the hover: the writer takes 38.5 s, comparing the pairs 141 ms a pair, and reading what the pointer changes 64 ms a hover.
- The picture taken after the pointer left had the bytes of the picture at rest each time, 143 and 488 times, and was read into points each time.

## What Changes

The tool tells each hover, each element that was not hovered and each change as it does now, and writes the same files. It works on the pictures less often and in batches.

- The writer of the materials reads each picture once, and writes the cuts and the pictures of a run on several threads.
- A picture whose bytes are those of the picture at rest is not read into points.
- The picture under the pointer is read on another thread than the one that drives the engine. The next hover waits only for whether the page came back to rest.
- The points of two pictures are compared without a copy of either.

Measured with a copy of the tool that does all of this, with `materials.json` and each file of pictures and cuts the same as those of the tool now, in two runs each:

| Call | Now | After |
| --- | --- | --- |
| `hovers`, 46 screens | 75.6 s | 28.4 s |
| `compare` with the hover, 46 screens | 174.3 s | 107.7 s |
| `compare` without the hover | 26.3 s | 22.6 s |

What this does not do:

- It does not make the pictures smaller and does not shorten the waits. After this change a hover takes 426 ms, of which about 410 ms are the two waits of 100 ms and the two pictures of 16,384 points. Pictures as high as the content alone took `compare` to 69.1 s and told 2 hovers and 2 changes fewer and 2 elements more as not hovered. A shorter wait loses what answers the pointer later than the wait.
- It does not read only the surroundings of an element. That told 42 of 1,225 hovers otherwise, and cuts a layer whose points on the edge of the surroundings are those of the page at rest.
- It does not force the state of an element in place of the pointer. That told 42 of 155 hovers otherwise.
- It does not draw in more lanes than 4. Eight lanes took `compare` to 70.4 s with the same files in the runs made, and under more load a wait can end at another moment.
