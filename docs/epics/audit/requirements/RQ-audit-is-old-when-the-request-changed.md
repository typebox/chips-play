---
id: RQ-audit-is-old-when-the-request-changed
title: An Audit Is Old When the Request Changed
---
An audit is of today when its `request.json` has exactly the bytes that `chips audit-request` prints
today. For that, chips takes the `model` from `request.json`. In each other case, the audit is
`old`:

- A file of the request changed, or the trace names other lines.
- There is no current trace, or a request cannot hold a file.
- Somebody wrote the request in another way, or asked another question.
- `request.json` is not one JSON object in UTF-8, or its `model` is not a string with [the form of a
  model](RQ-audit-request-takes-four-words.md).

chips shows no flag of an old audit. `chips reply` still prints its text.
