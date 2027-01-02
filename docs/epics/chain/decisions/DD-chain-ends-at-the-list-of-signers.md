---
id: DD-chain-ends-at-the-list-of-signers
title: The Chain Ends at the List of Signers
---
chips shows the fingerprint of `<signers>`, and it says nothing about who wrote that list. It does
not look for a signature of the list.

**Why:** A signature of the list needs a key that somebody trusts, and so a second list. That one
needs a third one. Each chain of this kind has a last part that a person must trust for another
reason. chips makes that part small, which is a short text file, and shows its fingerprint. So a
person can compare it with a copy from a place that they trust.
