---
id: RQ-audit-agrees-with-common-tools
title: Common Tools Can Check an Audit
---
The output of `chips audit-request` is the exact file that `chips ask` sends and keeps, up to 16
MiB. So `cmp` can compare the request of today with the one in a record, and `sha256sum` gives the
fingerprint that is in `record.txt`. Each program that knows JSON can read the request.
