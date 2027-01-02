---
id: RQ-audit-request-has-the-files-of-today
title: The Request Has the Files of Today
---
The request is one JSON object on one line, with one `\n` after it. It has no space between its
parts, and these keys in this order:

- `model`: `<model>`.
- `max_tokens`: 16000.
- `system`: [the question](../decisions/DD-audit-asks-one-fixed-question.md), with no `\n` at its
  end.
- `messages`: a list with one object. Its `role` is `user`, and its `content` is a list of texts.
  Each text is an object with the `type` `text` and the `text`.

The texts are in this order, and each one has a full file after an empty line:

- The requirement. It starts with the line `requirement: <path>`.
- Each file with a test that has the tag of the requirement, one time, in the order of the bytes of
  the paths. These are [the files that the approval
  counts](../../approval/requirements/RQ-approval-counts-each-file-with-a-test.md), in each language
  of this build. It starts with the line `test: <path>`.
- Each file of the trace, in the order of the trace. It starts with the line `code: <path>` and the
  line `lines that the tests ran: <lines>`. `<lines>` is as in the trace.

A file can be there as a test and also as code. The paths are those in `<folder>`, with `/`.

In a string, `"` and `\` have a `\` before them. The characters U+0008, U+0009, U+000A, U+000C and
U+000D are `\b`, `\t`, `\n`, `\f` and `\r`. Each other character before U+0020 is `\u00` and two
digits from `0` to `9` and `a` to `f`. All the rest is as it is, in UTF-8. Nothing in a file
changes: a U+FEFF at its start and its `\r` stay.

Each of these files is UTF-8 and has at most 1 MiB. When not, there is one line on standard error
for each wrong file, in the order of the bytes of the paths. It starts with `<path>: `, and chips
ends with 3. The full request has no limit here, but `chips ask` takes at most 16 MiB.
