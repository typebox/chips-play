---
id: RQ-check-run-names-each-finding
title: Check-run Names Each Finding
---
When one or more receipts do not agree, chips ends with 1 and standard output is empty. Standard
error has one line for each finding, and no other line:

```text
<id>: requirement: <reason>
<id>: test: <reason>
<id>: run: <path>:<line>  <word>
```

- `requirement`: the receipt is not for the requirement as it is now.
- `test`: no scenario has the tag of the requirement, so the report cannot show it.
- `run`: this test did not pass. There is one line for each such test. The place and the word are
  those of `chips verdicts`, with two spaces between them, and nothing comes after the word.

The lines are in the order of the bytes of the ids. For one id, `requirement` comes first. Then
comes `test`, or each `run` in the order of `chips verdicts`. There is no line for a receipt that
agrees, and none for a requirement with no receipt.
