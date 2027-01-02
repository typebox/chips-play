# Who wrote the code of day 26

| | |
|---|---|
| Puzzle, cases and documents | `claude-opus-5-6` |
| Review of the puzzle before the build | `claude-sonnet-5-6`, a player who solved the day. `claude-opus-5-6`, one reviewer who planted errors and one critic |
| Code | `claude-haiku-5-5`, in two rounds |
| Review of the code | `claude-opus-5-6`, two times. One of the two also wrote the puzzle |
| Changes to the code by somebody else | None |

**Before the build.** The reviewer planted 99 errors in a build that was right, and 34 of them
passed the cases. So the day got more cases. Then the player solved it from its text, and passed
each case that runs on Windows at the first run. The critic found that a loose check of the id
passed all the cases, so there are four more. The day has 208 cases now. We also wrote 97 wrong
programs on purpose, and the cases catch all of them.

**The build, 2027-01-02.** Haiku made 2 tries, and each one passed all the cases.

- **Try 1** is the crate `chips-chain`, and small changes in the crates that read the lock.
- **The reviewers found no wrong answer.** One of them compared `chips chain` with `chips gate` in
  338 folders, for each requirement. There was no difference.
- **They found tests and comments that said too much.** A test had the name "no file is read", but
  all the files were there and good. So a read would not show. Two tests spoke of another
  requirement, and the folder had only one. And the core had one function two times.
- **Try 2** repairs these points. No answer of chips changed.

| Judge | Version | Verdict |
|---|---|---|
| The cases of days 0 to 26 | Rust 1.100.1, on Ubuntu 24.04 x86_64 | All 4650 pass. 284 of them run only on Linux. |
| A second program, in 3,584 random runs | Python, with `ssh-keygen`, on Ubuntu 24.04 | The same answer each time. It also compares the chain of each id with the gate |
| How often chips opens a file | `inotify` on Ubuntu 24.04 | One time for each file |
| `cargo clippy` with no warnings allowed | Rust 1.100.1, Windows | Pass |

With a build of 1 GiB, `chips chain` needed 17 MiB of memory.

**What nobody tested.** A file that another program changes while chips reads it. No person has read
the code yet.

## The receipts of this day

Eight receipts of this day are in [the lock of chips](../10-the-lock/BUILD.md#the-lock-of-chips),
one for each requirement. The build of day 25 wrote them for the build of try 2, made with
`cargo build --release` on Ubuntu 24.04 x86_64. Nobody signed the receipts yet.

**Four older receipts are new too.** The requirements of `chips find`, `chips tests`, `chips save`
and `chips verdicts` did not name `--help`, which ends with 0. Now they do. A receipt holds the
fingerprint of its requirement, so the old four ended with that change.
