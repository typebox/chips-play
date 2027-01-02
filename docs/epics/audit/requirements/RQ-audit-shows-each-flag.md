---
id: RQ-audit-shows-each-flag
title: The Audit Shows Each Flag
---
The answer has one line or more for each requirement, in the order of `chips find`. Each line has
the id, two spaces and one of these:

- `missing`: there is no record for it.
- `old`: there is one, and [it is not of today](RQ-audit-is-old-when-the-request-changed.md).
- `unclear`: the status is not 200, or the reply has [no complete
  text](../../ask/requirements/RQ-ask-takes-only-a-complete-text.md), or the text has another form
  than the one below.
- `no flag`: the model found no reason.
- `flag: <reason>`: one line for each flag, in the order of the text. The same flag two times gives
  two lines.

chips splits the text at each `\n`, and empty lines do not count. Then the text has one of these two
forms:

- One line: `no flag`.
- One or more lines. Each one starts with `flag: `, and then comes one character or more. The first
  of them is not a space or a tab.

The form is exact: capitals, spaces and points count. chips prints each flag as it is in the text.

chips then ends with 0, also when there are flags. The 0 says only that chips read all the files.
