---
lens-of: RQ-audit-request-needs-a-current-trace
---
## Lens: why

An old trace names the wrong lines, and then the model reads the wrong code.

## Lens: engineer

One function of day 21 says if a trace is current. Compare the bytes that go into the request with
the fingerprint of the trace too, because a file can change between two reads.

## Lens: business analyst

A requirement with no test has no trace, so it gets no audit. Write its test first.
