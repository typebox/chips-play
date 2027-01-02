---
id: RQ-audit-request-needs-a-current-trace
title: The Request Needs a Current Trace
---
chips makes a request only when `<traces>` has a trace for `<id>`, and [this trace is
current](../../trace/requirements/RQ-trace-is-old-when-a-file-changed.md). When not, standard error
has one line that starts with `<traces>/<id>.txt: `, and chips ends with 3.

The traces of other requirements can be old. But each one must have the right form.
