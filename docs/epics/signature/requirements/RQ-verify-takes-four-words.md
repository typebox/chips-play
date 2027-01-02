---
id: RQ-verify-takes-four-words
title: Verify Takes Four Words
---
`chips verify` takes a file, a signature, a list of signers and a purpose, in this order. With
another number of words, or with an empty purpose, the command line is wrong. There is one exception:
`chips verify --help`.
