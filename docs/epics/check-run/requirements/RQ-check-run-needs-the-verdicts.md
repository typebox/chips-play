---
id: RQ-check-run-needs-the-verdicts
title: Check-run Needs the Verdicts
---
chips first takes the verdicts of `chips verdicts <folder> <report>`, by the same rules. When that
command has no answer, `chips check-run` has none too. It ends with 3, and standard error has the
same lines and no other line. So it says nothing about the lock then.
