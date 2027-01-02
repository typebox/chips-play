---
id: RQ-lost-needs-two-clear-folders
title: Lost Needs Two Clear Folders
---
chips goes through these steps, and it stops at the first one that goes wrong. Then there is no
answer, and chips ends with 3.

1. `chips find <before>` has a list. A folder with no requirement [has
   none](../../find-requirements/requirements/RQ-no-requirement-is-no-answer.md).
2. chips refuses nothing in the [folder of the
   debts](../../debt/requirements/RQ-debts-have-their-own-folder.md) of `<before>`, by the rules of
   the full gate. When there is no such folder, there is no debt.
3. `chips find <after>` has a list.
4. chips refuses nothing in the folder of the debts of `<after>`, by the same rules.

Standard error has the lines of this one step, and no other line. They are the lines of
`chips find`, or those of `chips full-gate` for the debts, in the same order. But a reader must know
which folder they are about:

- A line that starts with a path, such as `docs/x.md:2: ` or `chips.debts/x.txt: `, gets the folder
  as typed and a `/` before it. So it starts with `<before>/docs/x.md:2: ` or with
  `<after>/chips.debts/x.txt: `. When the folder as typed ends with `/`, there are two of them.
- The line of `chips find` about the folder itself already starts with the folder as typed, `:` and
  a space. It stays as it is.

After this start comes a reason in any words.
