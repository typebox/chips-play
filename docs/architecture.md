# Architecture

## The crates

| Crate | What it is | May depend on |
|---|---|---|
| `chips-core` | The part that you must trust: hash, verify, read a requirement, tie evidence to a build | No other crate of chips |
| `chips-plugin` | The one hook: the trait `Plugin`, the code that starts the right one, and the trait for a gate question | No other crate of chips |
| a plugin, from day 9 on | One feature | `chips-core`, `chips-plugin`, and the plugins of earlier days |
| `chips-tag` | The attribute `requirement` for tests in Rust. It is for the tests of other packages, and not a part of a build of chips. | No other crate |
| `chips` | The default build: a list of plugins | All of them |

The arrows go one way. The core never knows a plugin, so a plugin can be wrong without making the
core wrong.

The core has commands too, such as `chips hash`. They join through the same hook as each other
feature, but they are not crates of their own. Each one is a module of the crate `chips`, with one
file. It reads the command line, calls `chips-core` and prints the answer. So the plugins of days 1
to 8 are modules, and each plugin from day 9 on is a crate.

A plugin crate cannot use the code of the crate `chips`. When a module and a plugin need the same
code, move it to `chips-core`, and do not copy it. An example is the code that opens a regular file.

When two plugins need the same code, make it public in the plugin of the earlier day, and let the
later one use it. Then the core stays small.

## The rules

1. **The core stays small enough to read in full.** It prints nothing, reads no command line, uses
   no network and starts no AI. A new dependency of the core needs a written reason.
2. **chips is never the judge.** An outside tool or a person gives each verdict. A person types it
   into `chips evidence`, with the tool and its version. chips does not check that these words are
   true. This is also true when chips records evidence for chips.
3. **A plugin is compiled in.** chips loads no code at run time. A tool that checks a supply chain
   must not have an open door in it.
4. **One hook, not a framework.** The hook grows only when a day needs more from it.
5. **The cases are the contract.** They test a build from outside, so a build in another language
   that passes them is also chips.
6. **A proof is extra evidence for one build.** It covers the Rust code of this repository, for each
   input up to a set size. It does not replace a case.

## What the core depends on

| Crate | Version | Since | Why |
|---|---|---|---|
| `sha2` | 0.11 | Day 1 | Our own SHA-256 code would be more to trust, not less |
| `ed25519-dalek` | 3.0 | Day 3 | We do not write our own cryptography, and its strict check agrees with `ssh-keygen` |

A plugin can have a dependency too, and then the core does not get it. These are they:

| Crate | Version | Since | Who uses it | Why |
|---|---|---|---|---|
| `serde_json` | 1.0 | Day 12 | The plugins `chips verdicts`, since day 23 `chips graph`, since day 24 `chips ask`, and since day 25 `chips audit-request` and `chips audit` | [It reads the report of a test tool](epics/take-verdicts/decisions/DD-serde-json-reads-the-report.md), and [it writes the strings of an answer](epics/graph/decisions/DD-graph-answer-is-json.md). `chips ask` takes [only a complete text](epics/ask/requirements/RQ-ask-takes-only-a-complete-text.md) from a reply in JSON. `chips audit-request` writes [a request in JSON](epics/audit/requirements/RQ-audit-request-has-the-files-of-today.md), and `chips audit` reads the name of the model from it |
| `ureq` | 3 | Day 24 | The plugin `chips ask` | [It speaks HTTPS](epics/ask/decisions/DD-ask-uses-a-library-for-https.md) |

A crate can have optional parts, which Cargo calls features. The core turns the default features of
each dependency off, and turns on only what it uses. Code that is not in the build is code that
nobody has to trust.

`Cargo.lock` holds the exact version. A new line here, or a new version, is a decision and not a
choice of the builder.

## Write a plugin

Make a library crate that depends on `chips-plugin`:

```rust
use chips_plugin::{Exit, Plugin};
use std::{ffi::OsString, io::{self, Write}};

pub struct Hello;

impl Plugin for Hello {
    fn name(&self) -> &'static str { "hello" }
    fn summary(&self) -> &'static str { "Say hello" }
    fn run(&self, _: &[OsString], out: &mut dyn Write, _: &mut dyn Write) -> io::Result<Exit> {
        writeln!(out, "hello")?;
        Ok(Exit::Pass)
    }
}
```

## Write a gate question

A plugin adds a command. A **gate question**, since day 19, is a part of a build too.
`chips full-gate` asks it before it answers. It has one folder of its own in the repository, such as
`chips.debts`. The trait for it is next to `Plugin`, in the crate `chips-plugin`.

The full gate gives it the folder, each requirement with its fingerprint, the bytes of the list of
signers, and the date of today. It gives back a line for each unclear file, its findings, and its
lines for a yes. The name of the folder is `chips.` and then only small letters, so that a build
without this gate question refuses it. [It can take nothing
away](epics/debt/decisions/DD-gate-questions-only-add.md). Your build gives the full gate the list
of its gate questions, as it gives `main` the list of its plugins.

Since day 20, the gate question for the approvals has a list of its own: the plugins that find
tests. [When you write one for a new
language](epics/approval/decisions/DD-gate-question-gets-what-the-gate-read.md), put it in that list
too.

## Make your own build

A build is a program with a list. Your plugins can live in your own repository, public or private:

```rust
fn main() -> std::process::ExitCode {
    chips_plugin::main(env!("CARGO_PKG_VERSION"), &[&my_plugin::Hello])
}
```
