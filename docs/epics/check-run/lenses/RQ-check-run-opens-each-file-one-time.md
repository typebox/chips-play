---
lens-of: RQ-check-run-opens-each-file-one-time
---
## Lens: why

A file can change between two reads. Then the answer is about two different files.

## Lens: engineer

`chips find` gives the fingerprint of each requirement, and `chips tests` gives the bytes of each
file with a test. So give their results to the next step, and do not open a file again.

## Lens: business analyst

The answer is about one set of files, and not about a mix of before and after.
