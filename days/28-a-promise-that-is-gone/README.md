# Day 28: a promise that is gone

Ben gives the documents of the house new folders. He moves forty files on one afternoon. The gate
says yes, and the release goes out.

In March, Ana asks: "Where is the promise about the fire exit?"

"Each promise has a receipt," says Ben. "The gate said yes."

Mia looks. The requirement is gone, and its receipt is gone too. "The gate goes through the list,
and asks for a receipt for each line," she says. "It cannot ask about a line that is not there."

**Your task**

`chips lost <before> <after>` compares two folders of one repository: an older one and a newer one.
It asks one question. Is each requirement and each debt of `<before>` still in `<after>`?

**Yes:** nothing is gone. chips prints the id of each requirement of `<before>`, one on each line
and in the order of the bytes, and ends with 0:

```text
RQ-back-door
RQ-fire-exit
RQ-one-door
```

**No:** chips ends with 1, and standard output stays empty. Standard error has one line for each
thing that is gone:

```text
RQ-back-door: debt: chips.debts/RQ-back-door.txt
RQ-fire-exit: requirement: docs/epics/house/requirements/RQ-fire-exit.md
```

- **`requirement`**: `chips find` lists this id in `<before>`, and not in `<after>`. After it comes
  the path that `chips find` shows for it in `<before>`.
- **`debt`**: `<before>` has a debt for this id, and `<after>` has none. After it comes
  `chips.debts/<id>.txt`.

Nothing comes after the path, and there is no other line. The lines are in the order of the ids.
When a requirement and its debt are both gone, there are two lines, and `requirement` comes first.

**Only the id counts:**

- A requirement with another path, another title or another text is not gone. When the text changed,
  the receipt is old, and the gate says no.
- A requirement with another id **is** gone. An id never changes, so the new id is a new promise.
- A debt with another due date or other words is not gone.
- chips says nothing about a requirement or a debt that is new.

**The steps**

chips stops at the first step that goes wrong. The first one ends with 2, and the others with 3:

1. There are two words. If not, standard error shows `chips lost <before> <after>`.
2. `chips find <before>` has a list.
3. The debts of `<before>` are clear: the full gate of day 19 would refuse none of them. No debts
   are fine too.
4. `chips find <after>` has a list.
5. The debts of `<after>` are clear.

In steps 2 to 5, standard error has the lines that `chips find` or the full gate has for them. But
now there are two folders, and a reader must know which one a line is about. So put the folder
before the path, as the person typed it, and a `/`:

```text
before/docs/epics/garden/requirements/RQ-back-door.md:2: a reason in your own words
after/chips.debts/RQ-fire-exit.txt:4: a reason in your own words
```

`chips find` also has lines about the folder itself, such as "there is no requirement". They already
start with the folder as typed, so they stay as they are.

Why only the first folder that goes wrong? `<before>` is often an old commit, and nobody can repair
that. Then you choose another one, and its lines are the ones that you need first.

**Is a requirement gone, and its debt stays?** The full gate refuses a debt of a requirement that is
not there. So step 5 goes wrong, and chips names the file of that debt.

**Everything is gone?** Then `chips find <after>` has no list. So the exit code is 3, and not 1.
That is no yes either.

`chips lost --help` shows the usage on standard output and ends with 0. When `--help` is one of the
two words, it is only a name.

**Is there an easy way to be wrong?**

Count. Ben had three requirements before, and he has three now. What does a count say when one is
gone and another one is new?

**If you write in Rust**

This day is a crate of its own, `chips-lost`. Most of the work is in the build already:

- `chips-find` gives the ids and the paths. It gives its errors as lines of text. Some are about a
  file, and one is about the folder itself. Do not guess the kind from the text. Add a small public
  function that knows it.
- `chips-debts` reads the debts, but only for the full gate, and that needs a date. Add a small
  public function that gives the ids of the debts, or the lines for what it refuses.
- Change no answer of an older day.

**Check it with tools that know nothing about chips**

[Check your program by hand](../README.md#check-your-program-by-hand) says how to start `chips`.
Start these commands in the folder of the repository, in Git Bash on Windows. In this case, each
requirement has a signed receipt:

```sh
mkdir -p target
rm -rf target/lost
cp -r days/28-a-promise-that-is-gone/cases/the-gate-says-yes-to-both-folders/files target/lost
cd target/lost
chips gate before app signers
chips gate after app signers
chips lost before after
```

The gate says yes two times, with three lines each time. But it is not the same three lines. Now
look for the two things with `comm`, and without `chips lost`. `comm -23` prints each line that is
only in the first list:

```sh
export LC_ALL=C
comm -23 <(chips find before | cut -d ' ' -f 1 | sort) <(chips find after | cut -d ' ' -f 1 | sort)
comm -23 <(ls before/chips.debts) <(ls after/chips.debts)
unset LC_ALL
cd ../..
```

`comm` needs both lists in the order of the bytes. `LC_ALL=C` gives `sort` and `ls` that order.

Some things have no case, so check them yourself:

- How often chips opens a file. On Linux, go to the folder `target/lost`. There
  `strace -f -e trace=openat chips lost before after` shows a line for each open. Count the lines
  with the name of each file. Each requirement and each debt has one line, and there is none with
  `chips.lock/`.
- A requirement or a debt that chips has no permission to read: there is no answer, and chips ends
  with 3. A receipt that it cannot read changes nothing.
- The reason in a message. A case looks only at the start of the line.

## New today: get the older folder from Git

chips starts no Git. You make `<before>` yourself, and Git has a command for it: `git worktree add`
puts an older commit in a folder of its own. Your own files stay as they are. Try it in a small
repository:

```sh
rm -rf target/history target/history-before
cp -r days/28-a-promise-that-is-gone/cases/a-requirement-and-its-debt-are-gone/files/before target/history
cd target/history
git init -q
git config user.name Ben
git config user.email ben@example.com
git config core.autocrlf false
git add .
git commit -q -m "Three promises and a debt"
git rm -q docs/epics/house/requirements/RQ-fire-exit.md chips.debts/RQ-fire-exit.txt
git commit -q -m "New folders for the house"
git worktree add -q --detach ../history-before HEAD~1
chips lost ../history-before .
git worktree remove ../history-before
```

Is your repository too large for a second copy? `git archive` can take only the folders that you
name:

```sh
mkdir ../history-before
git archive HEAD~1 docs chips.debts | tar -xf - -C ../history-before
chips lost ../history-before .
cd ../..
```

Git stops when that commit has no folder with one of these names. Did it have no debts yet? Then
leave out `chips.debts`. But do not forget that name when there were debts, and look if the folder
is there after the command. chips cannot name a debt that is not in `<before>`.

**Which commit?** Take the one of your last release. Then the question is: what did we promise the
last time, and is it still there?

Is your work on a branch? Then other people can add requirements to `main` after you start. In your
folder they are not there yet, and chips names them as gone. So take the commit where your branch
starts. `git merge-base main HEAD` prints it.

Is your project in a folder of a larger repository? `git worktree add` makes a copy of all of it. So
`<before>` is then the folder of your project in that copy.

**Does chips refuse a file in `<before>`?** You cannot repair an old commit. Take a later one, in
which `chips find` has a list. The answer is then only about the time after it.

**Does chips refuse a debt there that looks right?** On Windows, Git can change the line ends when
it makes the folder. Remove the folder as before, with `git worktree remove`. Then make it again
with `git -c core.autocrlf=false worktree add`. For `git archive`, write
`git -c core.autocrlf=false archive`.

## And then a person decides

chips cannot know if somebody wanted the change. It names the thing, and you ask:

- **Was it a mistake?** Take the file back from the older commit. The line has its path, and
  `git restore --source=<commit> -- <path>` does it. Its receipt is gone too? It was in
  `chips.lock/<id>.txt`, and its signature in `chips.lock/<id>.txt.sig`. They come back in the same
  way.
- **Did the requirement get a new id?** Then the new document must name the old one. Read both.
- **Did the team pay the debt?** Then it is right that the file is gone. Somebody must say so.
- **Does the team not want the promise any more?** That can be right too. Write the reason in the
  message of the commit, so that the review sees it.

There is no file in which you can allow it, and chips says no each time for these two folders. After
the next release, you compare with a newer folder, and the line does not come back.

**What a yes does not say**

- **That each promise is as strong as before.** Somebody can write weaker words below the same id.
  The gate says no until there is a new receipt, and after that it says yes. So read the changes in
  `docs`.
- **That a debt is the same.** A due date can move to the year 9999. Read the changes in
  `chips.debts`.
- **That each test and each decision is still there.** No gate asks for a decision, and this command
  does not ask for it either.
- **Anything about receipts, signatures, waivers and approvals.** The gates ask for them. But when
  somebody deletes the full folder `chips.approvals`, the full gate does not ask any more. Then no
  line of its yes has `approved by`.
- **That you gave the right folder.** When `<before>` is too new, the thing was gone already. And
  when both words name the same folder, nothing can be gone.
- **That your last commit has each promise.** With `.`, chips reads the files in your folder, and a
  file can be there and not in the commit. So look at `git status` first.

**The gates do not change.** No gate starts this command. [The
decision](../../docs/epics/lost/decisions/DD-lost-does-not-ask-why.md) says why.

**The idea behind it:** [set difference](../../docs/concepts/set-difference.md)

**Requirements of this day**

- [Common Tools Agree With
  Lost](../../docs/epics/lost/requirements/RQ-lost-agrees-with-common-tools.md)
- [The Answer of Lost Comes Only From the
  Files](../../docs/epics/lost/requirements/RQ-lost-answer-comes-from-the-files.md)
- [Lost Names Each Debt That Is
  Gone](../../docs/epics/lost/requirements/RQ-lost-names-each-debt-that-is-gone.md)
- [Lost Names Each Requirement That Is
  Gone](../../docs/epics/lost/requirements/RQ-lost-names-each-requirement-that-is-gone.md)
- [Lost Needs Two Clear
  Folders](../../docs/epics/lost/requirements/RQ-lost-needs-two-clear-folders.md)
- [Lost Opens Each File One
  Time](../../docs/epics/lost/requirements/RQ-lost-opens-each-file-one-time.md)
- [Lost Says Yes When Nothing Is
  Gone](../../docs/epics/lost/requirements/RQ-lost-says-yes-when-nothing-is-gone.md)
- [Lost Takes Two Folders](../../docs/epics/lost/requirements/RQ-lost-takes-two-folders.md)

**Decisions of this day**

- [Lost Compares Ids and No
  Count](../../docs/epics/lost/decisions/DD-lost-compares-ids-and-no-count.md)
- [Lost Does Not Ask Why](../../docs/epics/lost/decisions/DD-lost-does-not-ask-why.md)
- [Lost Names Only What No Gate
  Names](../../docs/epics/lost/decisions/DD-lost-names-only-what-no-gate-names.md)
- [Lost Takes Folders and Starts No
  Git](../../docs/epics/lost/decisions/DD-lost-takes-folders-and-starts-no-git.md)
