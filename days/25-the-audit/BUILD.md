# Who wrote the code of day 25

| | |
|---|---|
| Puzzle, cases and documents | `claude-opus-5-6` |
| Review of the puzzle before the build | `claude-sonnet-5-6`, a player who solved the day. `claude-opus-5-6`, one reviewer who planted errors and one critic |
| Code | `claude-haiku-5-5`, in three rounds |
| Review of the code | Two times `claude-opus-5-6`. The two did not know of each other. One more looked at try 2 |
| Changes to the code by somebody else | None |

**Before the build.** The player solved the day from its text, and passed each case at the first
run. There were 161 cases then. The reviewer planted 91 errors in a build that was right, and 62 of
them passed the cases. One of them left out the tests in Rust, C# and Python. So the day has 188
cases now. We also wrote 73 wrong programs on purpose, and the cases catch all of them.

**The build, 2027-01-02.** Haiku made 3 tries, and each one passed all the cases.

- **Try 1** is the crate `chips-audits`, with its two commands.
- **No case showed the one wrong message.** A trace can be old for two reasons at the same time.
  Then chips wrote a line for each reason, and the requirement asks for one line. The exit code was
  right. Both reviewers found it. The cases were locked, so a unit test holds it now.
- **The reviewers found smaller points.** chips read each requirement two times. Some code of day 21
  was there again. No test looked at the check for a file that changes between two reads. And some
  comments were not true.
- **Try 2** repairs them. **Try 3** corrects five comments, and changes no code.

The judge ran the random test on try 2, and the other checks on try 3.

| Judge | Version | Verdict |
|---|---|---|
| The cases of days 0 to 25 | Rust 1.100.1, on Ubuntu 24.04 x86_64 | All 4442 pass. 259 of them run only on Linux. |
| A second program, on 7,520 random folders and replies | Python, on Ubuntu 24.04 | The same answer each time |
| `cargo clippy` with no warnings allowed | Rust 1.100.1, Windows | Pass |

A reviewer also compared requests of try 1 with the JSON of Python, byte by byte. They had Windows
line ends, a NUL, control characters, and letters that are not ASCII. All were equal.

**What we know and left.** chips holds all the records in memory. 1,000 records with 266 MB of
requests needed 512 MB in try 1.

**What nobody tested.** A unit test changes a file between two requests, but no test changes it in
the short time between two reads. Nobody used this on a real requirement of chips, because chips has
no traces of its own tests yet. No person has read the code yet.

## The receipts of this day

Ten receipts of this day are in [the lock of chips](../10-the-lock/BUILD.md#the-lock-of-chips), one
for each requirement. The build of day 22 wrote them for the build of try 3, made with
`cargo build --release` on Ubuntu 24.04 x86_64. Nobody signed the receipts yet.
