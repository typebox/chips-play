---
id: RQ-audit-has-no-answer-for-unclear-files
title: The Audit Has No Answer for Unclear Files
---
Both commands stop at the first step that goes wrong. Then they end with 3, and standard error has
the lines of that step:

1. The documents, as in `chips find`.
2. Only for `chips audit-request`: `<id>` is in the list of `chips find`. When not, there is one
   line that starts with `<id>: `.
3. The tests, in each language of this build: the lines of `chips approval`.
4. The folder `<traces>`, as in `chips graph`.
5. Only for `chips audit`: [the folder `<audits>`](RQ-audit-reads-a-folder-of-records.md).
6. The files of the traces that chips compares: the trace of `<id>`, or each trace whose requirement
   has a record. When chips cannot read one of these files, there is one line for it that starts
   with `<path>: `. The lines are in the order of the bytes of the paths. [What is not the
   file](../../trace/requirements/RQ-trace-is-old-when-a-file-changed.md), such as a link, makes the
   trace old, and is no error here.

Then `chips audit-request` looks if [the trace is
current](RQ-audit-request-needs-a-current-trace.md), and last if [the request can hold each
file](RQ-audit-request-has-the-files-of-today.md).
