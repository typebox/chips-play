---
id: DD-check-run-compares-only-receipts
title: Check-run Compares Only Receipts
---
chips compares a requirement only when it has a receipt in the lock. It says nothing about the
others, also when their tests failed.

**Why:** With no receipt, nobody said `pass`, so there is nothing that can be wrong. The gate asks
for a receipt for each requirement, and `chips verdicts` shows each test that failed. A second
command for the same question is of no use.
