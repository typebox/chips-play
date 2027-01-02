---
id: RQ-chain-agrees-with-the-gate
title: The Chain Agrees With the Gate
---
For the same `<folder>`, `<build>` and `<signers>`, `chips gate` says yes exactly when `chips chain`
says yes for each id in the list of `chips find`. The name of the signer is then the same in both.

When the gate says no, its lines are those of `chips chain` for each id, one after the other, in the
order of the ids.

**Check:** The cases show it for one requirement at a time. The judge compares the two commands on
many random repositories.
