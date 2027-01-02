# Who wrote the code of day 28

| | |
|---|---|
| Puzzle, cases and documents | `claude-opus-5-6` |
| Review of the puzzle before the build | `claude-sonnet-5-6`, a player who solved the day. `claude-opus-5-6`, one critic who planted errors |
| Code | `claude-haiku-5-5`, in three rounds |
| Review of the code | `claude-opus-5-6`, two times. One of the two also led the work on the puzzle |
| Changes to the code by somebody else | None |

**Before the build.** The player solved the day from its text, and passed each case that runs on
Windows at the first run. The critic planted 124 errors in a build that was right, and 11 of them
passed the cases on Windows. So there are five more cases. The critic also found that the page did
not say that chips reads your folder, and not your last commit. The day has 196 cases now. We also
wrote 107 wrong programs on purpose, and the cases catch all of them.

**The build, 2027-01-02 and 2027-01-03.** Haiku made 3 tries, and each one passed all the cases.

- **Try 1** is the crate `chips-lost`. `chips-find` got a public function that says if a line is
  about the folder or about something in it. `chips-debts` got one that gives the ids of the debts.
- **The reviewers found no wrong answer.** One of them compared 1,600 random runs with a second
  program. They also ran older commands from before and after the change about 14,100 times. Each
  answer was the same.
- **They found comments that were not exact,** and three tests that showed less than they said.
- **Try 2** repairs these points. **Try 3** repairs two of the new comments, which were not true
  yet. No answer of chips changed.

| Judge | Version | Verdict |
|---|---|---|
| The cases of days 0 to 28 | Rust 1.100.1, on Ubuntu 24.04 x86_64 | All 5075 pass. 313 of them run only on Linux. |
| A second program, in 1,582 random runs | Python, on Ubuntu 24.04 | The same answer each time. It also compares the answer with `comm` and with the full gate |
| A file or a folder that chips has no permission to read | On Ubuntu 24.04, as a user who is not root | No answer for a requirement or a debt. No change for a receipt |
| `cargo clippy` with no warnings allowed | Rust 1.100.1, Windows | Pass |

**What nobody tested.** A file that another program changes while chips reads it. No person has read
the code yet.

## The receipts of this day

Nine receipts of this day are in [the lock of chips](../10-the-lock/BUILD.md#the-lock-of-chips).
Eight are for the requirements of this day. One is for an older requirement, [Only Save Writes a
File](../../docs/epics/lock/requirements/RQ-only-save-writes-a-file.md). It did not name `chips ask`
as a command that writes files, so its text changed. The build of day 27 wrote them for the build of
try 3, made with `cargo build --release` on Ubuntu 24.04 x86_64. Nobody signed the receipts yet.
