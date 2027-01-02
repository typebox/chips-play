---
id: RQ-lost-takes-two-folders
title: Lost Takes Two Folders
---
`chips lost` takes the names of exactly two folders, in this order: `<before>` and `<after>`. Each
one is as for [`chips find`](../../find-requirements/requirements/RQ-find-takes-one-folder.md). Both
words can name the same folder. With another number of words it is a wrong command line. Then it
ends with 2, and standard error shows `chips lost <before> <after>`.

There is one exception: `chips lost --help`. It shows the usage on standard output and ends with 0.
When `--help` is one of the two words, it is a name like each other name.
