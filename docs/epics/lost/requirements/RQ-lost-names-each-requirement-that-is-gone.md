---
id: RQ-lost-names-each-requirement-that-is-gone
title: Lost Names Each Requirement That Is Gone
---
Both folders are [clear](RQ-lost-needs-two-clear-folders.md). A requirement is gone when
`chips find <before>` lists its id and `chips find <after>` does not. Only the id counts. So a
requirement with another path, title or text is not gone, and one with another id is.

When one or more requirements or [debts](RQ-lost-names-each-debt-that-is-gone.md) are gone, chips
ends with 1 and standard output is empty. Standard error has one line for each of them, and no other
line. The line of a requirement is this, and nothing comes after the path:

```text
<id>: requirement: <path>
```

The path is the one that `chips find <before>` shows. So it starts with `docs/`, and the folder is
not in it.

The lines are in the order of the bytes of the ids. For one id, `requirement` comes before `debt`.
