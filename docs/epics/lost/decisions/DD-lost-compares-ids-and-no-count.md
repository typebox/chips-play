---
id: DD-lost-compares-ids-and-no-count
title: Lost Compares Ids and No Count
---
chips compares the ids of the two folders. It does not compare how many requirements there are, and
it prints no count.

It also does not compare the texts. When the words of a requirement change, its receipt is not
[current](../../current-receipt/requirements/RQ-check-needs-all-three-to-agree.md) any more, and the
gate says no.

**Why:** One new requirement can hide one that is gone, because the count stays the same. A name
cannot hide like that. An id is the one thing of a document that [never
changes](../../foundations/decisions/DD-ids-are-short-names.md), so another id is another promise.
