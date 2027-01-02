---
id: RQ-audit-reads-a-folder-of-records
title: The Audit Reads a Folder of Records
---
Each folder in `<audits>` is [a record](../../ask/requirements/RQ-ask-record-has-one-form.md) of
`chips ask`. Its name is the id of the requirement. chips does not look at a name that starts with a
dot.

chips refuses all else. Then chips ends with 3. Each wrong name has one line or more on standard
error, in the order of the bytes of the names:

- The name is not an id, or it is not the name of a folder: one line that starts with
  `<audits>/<name>: `. A link is not a folder.
- The record is wrong: the lines of steps 1 and 2 of `chips reply <audits>/<name>`. A status that is
  not 200 and a reply with no complete text are no error here.

`<audits>` is as it is on the command line, and it can be a link itself. Names that are not UTF-8 or
that have a control character get one line together. It starts with `<audits>: `, and it comes
first. When chips cannot list `<audits>`, because it is not there or it is a file, there is one such
line too.

A record for an id that is not in the list of `chips find` must have the right form too. Then it
means nothing.
