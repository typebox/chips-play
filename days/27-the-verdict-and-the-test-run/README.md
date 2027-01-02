# Day 27: the verdict and the test run

Ben makes forty receipts before the release. For each one, he types `pass`.

Ana signs them all, and the gate says yes. Then Mia opens the page of the test tool.

"Why does the receipt of the fire exit say `pass`?" she asks. "The tool skipped that test."

"It was late," says Ben. "All the others passed."

He did not lie. He made one mistake in forty, and nobody compared his word with anything.

**Your task**

There are two records of the same test run. A person typed the verdict of the receipt, on day 5. The
test tool wrote the report, on day 12. Until now, chips did not compare the two.
`chips check-run <folder> <report>` does. The two words are the same as for `chips verdicts`.

**Yes:** the report shows a `pass` for each receipt in the lock. chips prints one line for each
receipt and ends with 0. These are the same lines as in `chips verdicts`:

```text
RQ-back-door  pass
RQ-one-door  pass
```

**No:** chips ends with 1, and standard output stays empty. Standard error has one line for each
**finding**:

```text
RQ-back-door: requirement: this is not the requirement of the receipt
RQ-back-door: test: no scenario has the tag of this requirement, so the report cannot show it
RQ-one-door: run: features/house.feature:4  skipped
```

- **`requirement`**: somebody changed the requirement after the receipt. The tests of today say
  nothing about the old text. The reason is in your own words.
- **`test`**: no scenario has the tag of this requirement, so the report cannot show it. The reason
  is in your own words.
- **`run`**: this test did not pass. There is one line for each such test. The part after `run: ` is
  the place of the test, two spaces and the word, as `chips verdicts` prints them. Nothing comes
  after the word.

One receipt can have more than one finding. The lines are in the order of the ids. For one id,
`requirement` comes first, and then `test` or each `run`. There is no summary, and no line for a
receipt that agrees.

**No receipt, no line.** When a requirement has no receipt, nobody said `pass` for it. So chips says
nothing about it, also when its test failed. The gate is the command that asks for a receipt for
each requirement.

**The steps**

chips stops at the first step that goes wrong. The first one ends with 2, and the others with 3:

1. There are two words. If not, standard error shows `chips check-run <folder> <report>`.
2. `chips verdicts <folder> <report>` has an answer. A list with a `fail` in it is an answer too. If
   there is none, the lines of that command are the only ones.
3. The lock is clear. If not, there is one line for each file that `chips save` refuses, in the
   order of the bytes of the paths.
4. The lock has one receipt or more. If not, there is one line, which starts with `chips.lock: `.

`chips check-run --help` shows the usage on standard output and ends with 0. When `--help` is one of
the two words, it is only a name.

**And the signatures?** chips does not open them here. A receipt with no signature is fine, and so
is one with a broken signature. So you can use this command **before** you sign, and that is its
best place. But step 3 is as strict as `chips save`. It refuses a signature file with no receipt
next to it, and one that is a link.

**Is there an easy way to be wrong?**

Look for findings, and say yes when you have none. What does your program say when the lock is
empty? It looked at nothing, and it found nothing wrong.

**If you write in Rust**

This day is a crate of its own, `chips-check-run`. Most of the work is in the build already:

- `chips-verdicts` reads the report, but it only prints. Give it a small public function that
  returns the verdicts as values, and let both commands use it. No answer of an older day changes.
- Call `chips-find` yourself, and keep the fingerprints. Give the ids to `tests_for` of
  `chips-tests`, and give its answer to the new function. Then you open no requirement a second
  time.
- `chips-lock` reads the lock, and it names the signatures without opening them.

**Check it with tools that know nothing about chips**

[Check your program by hand](../README.md#check-your-program-by-hand) says how to start `chips`.
Start these commands in the folder of the repository, in Git Bash on Windows. One case has the
report that Reqnroll wrote, and a receipt for each requirement:

```sh
mkdir -p target
rm -rf target/check-run
cp -r days/27-the-verdict-and-the-test-run/cases/a-report-of-reqnroll-and-a-receipt-for-each-requirement/files target/check-run
cd target/check-run
chips check-run . report.ndjson
grep -c -x "verdict: pass" chips.lock/*.txt
grep -o '"status":"[A-Z]*"' report.ndjson | sort | uniq -c
```

The first `grep` finds `verdict: pass` in each of the seven receipts. The second one shows three
results that are not `PASSED`. They belong to only two receipts, but chips names five of the seven.
For the other three, the report has no result: one requirement has no scenario, one scenario did not
run, and one scenario has no step. No result is not a pass.

Now look at one fingerprint. The two commands print the same 64 characters:

```sh
sha256sum docs/requirements/RQ-red-door.md
grep "^requirement-sha256" chips.lock/RQ-red-door.txt
cd ../..
```

Some things have no case, so check them yourself:

- How often chips opens a file. On Linux, go to the folder `target/check-run`, and make a signature
  there with `echo x > chips.lock/RQ-one-door.txt.sig`. Then
  `strace -f -e trace=openat chips check-run . report.ndjson` shows a line for each open. Count the
  lines with the name of each file. There must be none with `.sig`.
- A file that chips has no permission to read. A signature of this kind changes nothing.

## New today: two records of one event

Make a wrong receipt yourself. In this case, the test of `RQ-one-door` failed:

```sh
rm -rf target/wrong
cp -r days/27-the-verdict-and-the-test-run/cases/no-receipt-and-a-test-that-failed/files target/wrong
cd target/wrong
echo "the program" > app
file=docs/epics/house/requirements/RQ-one-door.md
chips evidence $file app pass Reqnroll 3.0.0 > evidence.txt
chips receipt $file app evidence.txt > receipt.txt
chips save . receipt.txt
chips check-run . report.ndjson
cd ../..
```

Three commands accepted your `pass`, because they cannot know better. The fourth one has a second
record, and it shows the test that failed.

An accountant does this each month, with the list of the company and the list of the bank. The name
for it is [reconciliation](../../docs/concepts/reconciliation.md). It needs two records that come
from two places, and both must be there. **A record that is not there is no agreement.**

**So do this before each release:** run the tests, make the receipts, and start `chips check-run`.
Sign only after a yes.

Does a `test` line stay, because the tests of a requirement are not in Gherkin? Then this command
cannot say yes. Look at the result of those tests yourself before you sign that receipt.

Did you copy each verdict from this report? Then the two records do not come from two places. chips
then finds only a mistake in the copy, a later change of a requirement or a test, and a receipt with
no test. That is still worth one command.

**What a yes does not say**

- **Which program ran.** A report does not name the build. So chips does not compare the build in a
  receipt, and not the tool or its version. Two receipts for two different builds can both agree
  here. `chips gate` finds that.
- **When the tests ran.** An old report can agree with a new receipt, also when somebody changed the
  requirement between the two. Use the report of the run that you just made.
- **That nobody changed the report.** A report is a file with no signature, and a person can change
  it. Take it directly from the place where the tests ran.
- **That the test is good.** A test can pass and check the wrong thing.
- **Anything about a requirement with no receipt.**

**A limit of today:** chips reads only reports about Gherkin. So a requirement with only tests in
Rust, C# or Python gets the finding `test`, also when they passed. That line does not say that
something is broken. It says that this report cannot show it.

**The gate does not change.** It still reads only receipts and no report. [The
decision](../../docs/epics/check-run/decisions/DD-check-run-is-not-the-gate.md) says why. chips is
not the judge here too: it runs no test, and it only compares what two others said.

**New word:** [test run](../../docs/dictionary/test-run.md)

**The idea behind it:** [reconciliation](../../docs/concepts/reconciliation.md)

**Requirements of this day**

- [Check-run Agrees With the
  Verdicts](../../docs/epics/check-run/requirements/RQ-check-run-agrees-with-the-verdicts.md)
- [The Answer of Check-run Comes Only From the
  Files](../../docs/epics/check-run/requirements/RQ-check-run-answer-comes-from-the-files.md)
- [Check-run Names Each
  Finding](../../docs/epics/check-run/requirements/RQ-check-run-names-each-finding.md)
- [Check-run Needs a Clear
  Lock](../../docs/epics/check-run/requirements/RQ-check-run-needs-a-clear-lock.md)
- [Check-run Needs a
  Receipt](../../docs/epics/check-run/requirements/RQ-check-run-needs-a-receipt.md)
- [Check-run Needs the
  Verdicts](../../docs/epics/check-run/requirements/RQ-check-run-needs-the-verdicts.md)
- [Check-run Opens Each File One
  Time](../../docs/epics/check-run/requirements/RQ-check-run-opens-each-file-one-time.md)
- [Check-run Says Yes When Each Receipt
  Agrees](../../docs/epics/check-run/requirements/RQ-check-run-says-yes-when-each-receipt-agrees.md)
- [Check-run Takes Two
  Words](../../docs/epics/check-run/requirements/RQ-check-run-takes-two-words.md)

**Decisions of this day**

- [Check-run Compares Only
  Receipts](../../docs/epics/check-run/decisions/DD-check-run-compares-only-receipts.md)
- [Check-run Does Not Compare the Build or the
  Tool](../../docs/epics/check-run/decisions/DD-check-run-does-not-compare-the-build.md)
- [Check-run Is Not the Gate](../../docs/epics/check-run/decisions/DD-check-run-is-not-the-gate.md)
- [A Record That Is Not There Is No
  Agreement](../../docs/epics/check-run/decisions/DD-check-run-missing-is-no-agreement.md)
