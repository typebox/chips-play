# Take the Verdicts

A test tool runs the tests and writes a report. chips reads the report, and prints a verdict for
each requirement that has a Gherkin scenario. It is `pass` only when the report says that each of
these scenarios passed. Since day 27, `chips check-run` compares this verdict with the receipts.
