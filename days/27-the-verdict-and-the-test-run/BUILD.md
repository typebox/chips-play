# Who wrote the code of day 27

| | |
|---|---|
| Puzzle, cases and documents | `claude-opus-5-6` |
| Review of the puzzle before the build | `claude-sonnet-5-6`, a player who solved the day. `claude-opus-5-6`, one critic who planted errors |
| Code | `claude-haiku-5-5`, in two rounds |
| Review of the code | `claude-opus-5-6`, two times. One of the two also led the work on the puzzle |
| Changes to the code by somebody else | None |

**Before the build.** The player solved the day from its text, and passed each case that runs on
Windows at the first run. The critic planted 49 errors in a build that was right, and 7 of them
passed the cases on Windows. Two of these were real holes, so there are four more cases, and one
case changed. The critic also found that the page did not warn about an old report. The day has 229
cases now. We also wrote 106 wrong programs on purpose, and the cases catch all of them.

**The build, 2027-01-02.** Haiku made 2 tries, and each one passed all the cases.

- **Try 1** is the crate `chips-check-run`. `chips-verdicts` got a public function that returns the
  verdicts, and `chips verdicts` uses it too.
- **The reviewers found no wrong answer.** One of them ran `chips verdicts` from before and after
  the change on 492 folders. Each answer was the same, byte for byte.
- **They found two comments that were not true,** and a branch that no input can reach. One comment
  said when this branch gives an error, and that was wrong too.
- **Try 2** repairs these points. No answer of chips changed.

| Judge | Version | Verdict |
|---|---|---|
| The cases of days 0 to 27 | Rust 1.100.1, on Ubuntu 24.04 x86_64 | All 4879 pass. 297 of them run only on Linux. |
| A second program, in 4,527 random runs | Python, on Ubuntu 24.04 | The same answer each time. It also compares the answer with `chips verdicts` and with the gate |
| How often chips opens a file | On Ubuntu 24.04, as a user who is not root | One time for each file, and never a signature |
| `cargo clippy` with no warnings allowed | Rust 1.100.1, Windows | Pass |

A report with 2 million results that failed needed 633 MiB of memory.

**What nobody tested.** A file that another program changes while chips reads it. No person has read
the code yet.

## A mistake in the judge

In one run on Linux, three cases of day 24 failed, and the build was good. Two large jobs ran at
that time. The false server of these cases answers too early when something pauses the test program
for a moment. We repaired the server in `days/run.rs`. No case changed.

## The receipts of this day

Nine receipts of this day are in [the lock of chips](../10-the-lock/BUILD.md#the-lock-of-chips), one
for each requirement. The build of day 26 wrote them for the build of try 2, made with
`cargo build --release` on Ubuntu 24.04 x86_64. Nobody signed the receipts yet.

`chips check-run` cannot compare them, because the cases of chips are not in Gherkin.
