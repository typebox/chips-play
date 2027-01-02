---
id: RQ-chain-agrees-with-common-tools
title: Common Tools Agree With the Chain
---
When `chips chain` says yes, `sha256sum` prints the same fingerprint for each of the five files. The
receipt has the fingerprints of the requirement and of the build in it, and the verdict `pass`.
`ssh-keygen -Y verify` accepts the signature for the shown signer and the purpose `chips-receipt`.

**Check:** Cases, with signatures from `ssh-keygen`. The judge compares chips with a second program
on many random repositories.
