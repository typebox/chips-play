---
id: DD-check-run-is-not-the-gate
title: Check-run Is Not the Gate
---
`chips check-run` is a command of its own, and a person starts it. No gate starts it or uses its
answer. [The gate still reads no report](../../gate/decisions/DD-gate-reads-receipts-only.md).

**Why:** The signed receipts stay in the repository for years, and a report is often gone after a
week. When the gate needs the report, it cannot give the same answer later.
