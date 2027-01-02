---
id: RQ-check-run-needs-a-clear-lock
title: Check-run Needs a Clear Lock
---
When there are verdicts, chips reads the full lock as `chips save` does, and it [refuses the same
files](../../lock/requirements/RQ-lock-is-read-in-full.md). When it refuses one or more, it ends
with 3. For each one, standard error has exactly one line, and it starts with its path. After it
come `:`, a space and a reason, or `:<line>:`, a space and a reason when `chips verify-receipt`
names a line. The lines are in the order of the bytes of the paths, and there is no other line.

chips opens no signature. So a missing signature, a signature of a stranger and a signature file
with wrong bytes change nothing. But chips refuses `<id>.txt.sig` when [its receipt is not
there](../../lock/requirements/RQ-file-in-the-lock-needs-its-requirement.md), when it is a link, or
when it is not a regular file.
