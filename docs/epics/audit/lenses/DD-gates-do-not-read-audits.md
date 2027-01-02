---
lens-of: DD-gates-do-not-read-audits
---
## Lens: why

A gate must give the same answer for the same files. A model cannot promise that.

## Lens: engineer

The crates of the gates do not depend on `chips-audits`. You can see that in their `Cargo.toml`.

## Lens: business analyst

Read the flags before you sign. That is the place where they help.
