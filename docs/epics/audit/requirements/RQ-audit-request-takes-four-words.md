---
id: RQ-audit-request-takes-four-words
title: The Request Command Takes a Folder, the Traces, an Id and a Model
---
`chips audit-request <folder> <traces> <id> <model>` prints the request of one audit and ends with
0. It sends nothing. With another number of words it is a wrong command line. Then it ends with 2,
and standard error shows `chips audit-request <folder> <traces> <id> <model>`.

Before it reads a file, chips checks two words, in this order. For the first wrong one there is one
line on standard error, and chips ends with 2:

- `<id>` has [the form of an id](../../requirement/requirements/RQ-requirement-id-has-one-form.md):
  `id: `.
- `<model>` has one or more characters, and each is an ASCII letter, a digit, or one of `.`, `-`,
  `_`, `:`, `/` and `@`: `model: `.

`chips audit-request --help` is the only other command line. It shows the usage on standard output
and ends with 0. When `--help` is one of the four words, it has no special meaning.
