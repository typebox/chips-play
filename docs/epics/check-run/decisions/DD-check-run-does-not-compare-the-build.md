---
id: DD-check-run-does-not-compare-the-build
title: Check-run Does Not Compare the Build or the Tool
---
chips does not look at the fingerprint of the build in a receipt, and it does not look at the tool
and its version. So two receipts for two different builds can both agree with one report.

**Why:** A report does not name the build that the tests ran. There is nothing in it to compare the
fingerprint with. The name of the tool in a receipt is text that a person typed, and a report can
write that name in another way. `chips gate` compares each receipt with one build.
