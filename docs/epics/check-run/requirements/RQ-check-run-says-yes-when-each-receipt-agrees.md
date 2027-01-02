---
id: RQ-check-run-says-yes-when-each-receipt-agrees
title: Check-run Says Yes When Each Receipt Agrees
---
A receipt agrees with the report when these two things are true:

- The fingerprint of the requirement in the receipt is that of the requirement as it is now.
- The verdict of `chips verdicts` for this requirement is
  [`pass`](../../take-verdicts/requirements/RQ-pass-needs-each-test.md).

When each receipt in the lock agrees, chips ends with 0. Standard output has one line for each
receipt: the id, two spaces, `pass` and a `\n`. The lines are in the order of the bytes of the ids.
A requirement with no receipt has no line, and it does not change the answer.
