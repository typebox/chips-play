---
id: RQ-chain-opens-each-file-one-time
title: The Chain Opens Each File One Time
---
`chips chain` opens each requirement, each receipt, each signature, `<build>` and `<signers>` one
time, and reads each one time. Each fingerprint that it prints comes from the bytes that it read and
compared. When one file has two of these roles, chips can open it one time for each role.

**Check:** By hand. The judge counts on Linux how often chips opens each file, and reads the code.
