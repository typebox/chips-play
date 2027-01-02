---
id: RQ-check-run-takes-two-words
title: Check-run Takes Two Words
---
`chips check-run` takes the name of exactly one folder and one report, in this order. Both are as
for [`chips verdicts`](../../take-verdicts/requirements/RQ-verdicts-takes-two-words.md), and the
report can be outside `<folder>`. With another number of words it is a wrong command line. Then it
ends with 2, and standard error shows `chips check-run <folder> <report>`.

There is one exception: `chips check-run --help`. It shows the usage on standard output and ends
with 0. When `--help` is one of the two words, it is a name like each other name.
