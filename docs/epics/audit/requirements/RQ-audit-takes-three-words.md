---
id: RQ-audit-takes-three-words
title: The Audit Takes a Folder, the Traces and the Audits
---
`chips audit <folder> <traces> <audits>` shows what the audits say about each requirement.
`<audits>` is [a folder with records](RQ-audit-reads-a-folder-of-records.md). With another number of
words it is a wrong command line. Then it ends with 2, and standard error shows
`chips audit <folder> <traces> <audits>`.

`chips audit --help` is the only other command line. It shows the usage on standard output and ends
with 0. When `--help` is one of the three words, it has no special meaning.
