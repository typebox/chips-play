# Day 0, step by step

The code of day 0 is there already. In five minutes you see how a day works: run the program, break
it, and repair it.

## Before you start

**Do you want to install nothing?** Then code in the browser:

1. Make your fork, and turn its pipelines on: steps 1 and 3 [below](#make-your-copy).
2. In your fork, press **Code**, then **Codespaces**, and then "Create codespace on main". GitHub
   opens an editor with a terminal, and Rust is there already. The time counts on your own account,
   so stop the codespace when you finish.
3. Go on with [step 1](#1-run-the-program). The terminal is not PowerShell, so the table before step
   1 is for you.

To work on your own computer, you need Git and Rust. Ask for their versions:

```powershell
git --version
cargo --version
```

If one of them does not answer, install [Git](https://git-scm.com) or [Rust](https://rustup.rs), and
open a new window. Did you install Rust some time ago? Then run `rustup update` first.

**Do you have the folder `chips-play` already?** Then go into it, and go on with [step
1](#1-run-the-program):

```powershell
cd chips-play
```

### Make your copy

You work in a fork: your own copy of chips-play on GitHub. After each push
it runs the cases, and it says which days you solved.

1. Open [the fork page of chips-play](https://github.com/typebox/chips-play/fork) and sign in. Press
   "Create fork".
2. Type this command. It asks for the address of your fork. Copy it from your browser now, while you
   see the first page of the fork. It looks like `https://github.com/ana/chips-play`.

```powershell
$fork = Read-Host "The address of your fork"
```

3. Open **Actions** in your fork, and press the button that turns the pipelines on.

Now get the files:

```powershell
git clone $fork chips-play
cd chips-play
```

Do you want no GitHub account? Then use this in place of the steps above. You can add a fork later:

```powershell
git clone https://github.com/typebox/chips-play.git chips-play
cd chips-play
```

**All commands of the guides run in this folder.** They are for PowerShell. On Linux, on a Mac and
in Git Bash, only these are different:

| In PowerShell | In another shell, also in the browser |
|---|---|
| `$env:CHIPS_DAY = 0` | `export CHIPS_DAY=0` |
| `$LASTEXITCODE` | `echo $?` |
| `$fork = Read-Host "The address of your fork"` | `read -r fork` |

## 1. Run the program

```powershell
cargo run -q -p chips -- nonsense
$LASTEXITCODE
```

**You see:** `chips: this build has no command 'nonsense'. See 'chips --help'.` and then `2`. That
number is the exit code. A script reads it, and 2 means that the command line is wrong.

## 2. Run the cases

```powershell
$env:CHIPS_DAY = 0
cargo test -p chips --test days
```

**You see:** `test result: ok`. The three cases of this day are green. Cargo says `1 passed`,
because one test of Cargo runs all the cases.

## 3. Break it

Open `crates/chips-plugin/src/lib.rs`. Look for the text `this build has no command`. It is in the
function `run`. Take away the two `'` around `{}`, so that the line is:

```rust
        "chips: this build has no command {}. See 'chips --help'.",
```

Save the file, and run the cases again:

```powershell
cargo test -p chips --test days
```

**You see:** `FAILED`, and this line:

```text
00-the-empty-tool\cases\unknown-command: stderr-has: "'nonsense'" is not in "chips: this build has no command nonsense. See 'chips --help'.\n"
```

Read it from left to right: the case, the rule that is broken, what the case wants, and what your
program wrote. Each red case tells you this. Now open the folder of the case,
`days/00-the-empty-tool/cases/unknown-command`. Its files are small, and they say the same.

## 4. Repair it

Put the two `'` back, and run the cases again. They are green.

That is how each day works: run the cases, read the first red one, change the code, and run them
again.

## 5. Finish day 0

You finish a day with a push to your fork. First ask where your copy sends a push:

```powershell
git remote -v
```

**You see:** the address of your fork, two times. Is it another address? Then your copy is not from
a fork, so do not push yet:

- Do you want a fork? Do the steps 1 to 3 of [Make your copy](#make-your-copy). Then connect your
  copy to it:

```powershell
git remote set-url origin $fork
git pull --no-rebase --no-edit origin main
```

- Do you want no fork? Then you are ready here. On the website, open [the page of day
  0](https://typebox.github.io/chips/days/00-the-empty-tool/index.html#cases). Press "I play without
  a fork", and mark the day yourself.

Each commit shows your name and your address to everybody. GitHub has a private address for you, in
Settings, at "Emails". Is this your first commit on this computer? Then tell Git who you are, with
your own name and address:

```powershell
git config --global user.name "Ana"
git config --global user.email "ana@example.com"
```

Your files are the same as at the start, so the commit of this day is empty:

```powershell
git commit --allow-empty -m "Day 0: I know the way"
```

Now push it. The first time, Git can ask you to sign in to GitHub:

```powershell
git push
```

**You see:** in your fork, at **Actions**, a new pipeline. When it is finished, the job "Day 0" is
green. A day that you did not solve yet has no job. The page of the pipeline says which day is next.

Now open [the website](https://typebox.github.io/chips/#play), and give the name of your fork at
"Play in your fork". It reads the pipeline, and opens day 1.

**Go on with [day 1](../01-the-fingerprint-of-a-file/GUIDE.md).** There you write the code yourself.
