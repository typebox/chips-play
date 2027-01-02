# Contributing

This page is for people who change chips itself, in the repository
[chips](https://github.com/typebox/chips). All commands and folders here are of that repository. To
play, start with [day 0, step by step](days/00-the-empty-tool/GUIDE.md).

- One day for each change, in order. Merge day N before you start day N+1.
- A day fits on one page. If it does not, it is two days.
- A day holds the puzzle, its cases, its documents, its new words and the code. Write the puzzle in
  plain words. Do not use a chips word before the day that explains it.
- The last part of the puzzle has links to the documents and the new words of the day. A new idea,
  such as the lens, gets a short text there on the day that needs it first.
- Write the code for the day, as small as the day allows.
- Each statement about chips is a requirement, and each choice with a reason is a decision. Both are
  in their epic, below `docs/epics`. Start a new epic for a new subject, and not for each day. The
  puzzle teaches the requirement. When a puzzle and a requirement do not agree, the requirement is
  right and the puzzle has an error.
- Each requirement and each decision has three lenses, in the folder `lenses` of its epic: why,
  engineer and business analyst. A lens gives one reader more information and never changes the
  document.
- Each case names the requirements that it shows, in its file `proves`. When no case can show a
  requirement, its document says who checks it.
- When a day shows that the plan is wrong, stop and change `docs/plan.md` first.
- After a push to `main`, the pipeline runs all days, publishes the website, and fills
  `typebox/chips-play` with `play/send.sh`. It brings the puzzle to the players, and not the answer.
  Do not commit to `typebox/chips-play` yourself, because then the pipeline stops there.
- `days/run.rs` and `.github` decide which days a fork solved. The website counts each version of
  them that is in the history of `main` of chips.

## Who writes the code

A small AI model writes the code of the example build. When a small model can solve a day from the
puzzle and the cases, the puzzle is clear. Then the cases are the real product. A stronger model, or
you, can write better code against the same cases.

- The builder gets the puzzle, the cases and the architecture. It does not get an answer.
- Fix the cases of the day before the builder starts. The builder never changes a case, a
  requirement or a decision.
- The builder is never the judge. The verdict comes from the cases and from a tool that knows
  nothing about chips.
- On a day with a proof, write and fix the statement to prove before the builder starts, like the
  cases. An input that makes the statement false goes back to the builder as a failing test. The
  builder never weakens the statement.
- Test each proof too: plant a mistake in the code, and the proof must fail. A proof that cannot
  fail says nothing.
- A proof says how large an input it covers. When a proof is too slow or not possible, the cases
  take its place, and `BUILD.md` says so.
- `BUILD.md` in the folder of the day names the model and says how many tries it needed. It gives
  the verdict of each judge with its version. It also names each change that somebody made after.
- When more than one model solves a day as a test, `docs/trials` keeps the log. Do not give it to a
  builder: it holds answers.

## How we write

We follow the writing rules of ASD-STE100, Simplified Technical English. ASD gives the standard to
each person who asks for it.

- Use one word for one meaning. [The dictionary](docs/dictionary/README.md) has our words.
- Give one instruction in a sentence of 20 words or less. A sentence that explains has 25 words or
  less.
- Say who does the action: "chips refuses the name", and not "the name is refused".
- Use the present tense and short, common words. Do not use idioms.
- Use a list when a sentence has more than three parts.

## Licence

chips has the licence [Apache-2.0](https://github.com/typebox/chips/blob/main/LICENSE). When you
give a change to chips, you give it under the same licence.

## Before you open a change

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo run --manifest-path site/Cargo.toml
```

The last command makes the website. It stops at a link that goes nowhere, so run it after each
change of a document.

Do you change something in `site`? Then also run `cargo fmt --check`,
`cargo clippy --all-targets -- -D warnings` and `cargo test` in that folder. Then make the website,
and run `node site/tests/fork.js` and `node site/tests/kitchen.js`. The last one needs Chrome or
Chromium.

The pipeline runs all of these on Linux too. It does not run the proofs of days 2, 4, 5, 6 and 8,
and it does not run on Windows or macOS. So run the proof of a day again when you change the code
that it is about. The file `PROOF.md` of that day says how.

Did you find a security hole? Do not write it in an issue. [SECURITY.md](SECURITY.md) says what to
do.
