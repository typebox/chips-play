---
id: RQ-only-save-writes-a-file
title: Only Save Writes a File
---
`chips save` writes the file of its receipt, and changes or deletes no other file. No other command
of chips writes, changes or deletes a file, with one exception.
[`chips ask`](../../ask/requirements/RQ-ask-keeps-a-record-first.md) writes its record into a new
folder that you name.

When the answer of `chips save` is not yes, it writes nothing. There is one exception: when chips
cannot print the path after it writes the file, it ends with 3 and the file stays.
