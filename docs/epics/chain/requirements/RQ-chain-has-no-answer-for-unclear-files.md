---
id: RQ-chain-has-no-answer-for-unclear-files
title: The Chain Has No Answer for Unclear Files
---
chips goes through these steps, and it stops at the first one that goes wrong. Then there is no
answer, and chips ends with 3.

1. `chips find <folder>` has a list. When it has none, standard error has the same messages.
2. `<id>` is in that list. When it is not, standard error has one line, which starts with `<id>: `.
   This line is not a finding. So none of `requirement:`, `build:`, `signature:` and `receipt:`
   comes directly after `<id>: `.
3. chips accepts the full lock, each signature with its receipt next to it, `<build>` and
   `<signers>`. When it refuses one or more of them, standard error has the lines that
   [`chips gate`](../../gate/requirements/RQ-gate-has-no-answer-for-unclear-files.md) has for them,
   in the same order.

This is so also when the refused file belongs to another requirement. Standard error has no other
line.
