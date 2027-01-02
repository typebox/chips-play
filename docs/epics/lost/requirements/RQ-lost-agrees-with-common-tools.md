---
id: RQ-lost-agrees-with-common-tools
title: Common Tools Agree With Lost
---
Take the ids from `chips find <before>` and from `chips find <after>`, and sort each list by its
bytes. `comm -23` then prints the ids that are only in the first list. They are the ids in the
`requirement` lines. The same is true for the names of the debts in the two folders and the `debt`
lines.

**Check:** Cases. The judge compares chips with `comm` on many random pairs of repositories, and
with a second program. It also compares the lines for unclear folders with those of `chips find` and
`chips full-gate`.
