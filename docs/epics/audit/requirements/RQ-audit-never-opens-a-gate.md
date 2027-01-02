---
id: RQ-audit-never-opens-a-gate
title: An Audit Never Opens a Gate
---
`chips gate`, `chips gate-with-waivers` and `chips full-gate` [do not read the
audits](../decisions/DD-gates-do-not-read-audits.md). Their output and their exit code are the same
with audits and without them, whatever the model said.

A folder with the name `chips.audits` is [a part that the full gate does not
know](../../debt/requirements/RQ-full-gate-refuses-a-folder-it-does-not-know.md). So the full gate
refuses it.
