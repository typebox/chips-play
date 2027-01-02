---
id: RQ-check-run-agrees-with-the-verdicts
title: Check-run Agrees With the Verdicts
---
Take the same `<folder>` and `<report>`, and only the ids with a receipt. When `chips check-run`
says yes, its lines are those of `chips verdicts` for these ids. When it says no, the place and the
word in each `run` line are those of a line with `fail`. Each such line of `chips verdicts` has one
`run` line.

**Check:** Cases. The judge compares the two commands on many random repositories, and with a second
program. It also compares the finding `requirement` with that of `chips gate`.
