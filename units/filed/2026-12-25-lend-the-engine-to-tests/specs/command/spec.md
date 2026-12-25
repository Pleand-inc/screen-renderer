## MODIFIED Requirements

### Requirement: What a killed run was writing is cleared by the next

A run SHALL write into a folder beside that of `--out`, whose name begins with that name and ends with `.unfinished`, and give it the name of `--out` at its end. A later run with the same `--out` SHALL clear at its start such a folder of a run that has ended, when no engine of that run runs then, and SHALL leave one into which another run still writes or whose engine still runs.

#### Scenario: A run after one that was killed

- **WHEN** the command is killed with SIGKILL while it takes pictures, and is run again with the same `--out` after the engines of the first run have ended
- **THEN** after the first run the folder of `--out` is not there and beside its place stands one folder whose name begins with the name of `--out` and ends with `.unfinished`, and after the second the folder of `--out` is there and none that ends with `.unfinished`

#### Scenario: A run while the engines of a killed one still run

- **WHEN** the command is killed with SIGKILL while it takes pictures and its engines are stopped with SIGSTOP, and is run again with the same `--out`
- **THEN** the second run ends with 0, and the folder of the first that ends with `.unfinished` is still there

#### Scenario: Two runs with one folder

- **WHEN** a second run with the same `--out` starts while the first takes pictures
- **THEN** the run that ends first writes the folder whole, and the other ends with the status 1, names the folder and leaves it as it is
