---
id: RQ-chain-takes-four-words
title: The Chain Takes Four Words
---
`chips chain` takes a folder, a build, a list of signers and an id, in this order. The first three
words are those of [`chips gate`](../../gate/requirements/RQ-gate-takes-three-words.md). With
another number of words it is a wrong command line. Then it ends with 2, and standard error shows
`chips chain <folder> <build> <signers> <id>`.

When `<id>` does not have [the form of an
id](../../requirement/requirements/RQ-requirement-id-has-one-form.md), chips reads no file and ends
with 2. Standard error then has one line, which starts with `id: `.

`chips chain --help` is the only other command line. It shows the usage on standard output and ends
with 0. When `--help` is one of the four words, it has no special meaning.
