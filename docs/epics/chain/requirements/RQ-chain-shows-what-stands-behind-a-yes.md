---
id: RQ-chain-shows-what-stands-behind-a-yes
title: A Yes of the Chain Shows What Stands Behind It
---
When the requirement `<id>` has a [current
receipt](../../gate/requirements/RQ-gate-needs-each-current-receipt.md) in the lock, `chips chain`
prints these lines and ends with 0. Each line is a name, `:`, a space, a value and a `\n`. The lines
have this order:

- `requirement`: the id.
- `requirement-file`: the path of the requirement, as `chips find` shows it.
- `requirement-sha256`: the fingerprint of that file.
- `build-sha256`: the fingerprint of `<build>`.
- `verdict`, `tool` and `tool-version`: the values of the receipt.
- `receipt-file`: `chips.lock/<id>.txt`.
- `receipt-sha256`: the fingerprint of that file.
- `signature-file`: `chips.lock/<id>.txt.sig`.
- `signature-sha256`: the fingerprint of that file.
- `signer`: the name of the signer, as `<signers>` has it.
- `signers-sha256`: the fingerprint of `<signers>`.

It prints no other line, and standard error is empty.
