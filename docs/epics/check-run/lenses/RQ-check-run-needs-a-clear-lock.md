---
lens-of: RQ-check-run-needs-a-clear-lock
---
## Lens: why

A damaged receipt can hide what a person said. So there is no answer as long as it is there.

## Lens: engineer

`read_lock` names each signature and does not open it. The gate opens them in a second step, and
this command does not need that step.

## Lens: business analyst

You can use this command before somebody signs. Who signed what is the question of the gate.
