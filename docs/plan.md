# The plan of days

**Status: accepted on 2026-12-29.** The order can still change when a day shows that it is wrong.

Each day needs only days before it. The line **Judge** names the outside tool that gives the verdict
on the build. On a day with a **Proof**, a proof tool gives one too. It looks for an input, up to a
set size, that makes a statement false. The cases stay the contract, because a build in any language
can run them.

- **Each day** brings its own documents: requirements, decisions, their lenses, and the new words.
- **Three ideas come first, by hand.** Day 0 shows the requirement and the decision, day 1 the
  dictionary, and day 2 the lens. chips then learns to read requirements (day 4), to find them and
  their lenses (day 9), and to use the dictionary (day 14).
- **Days 1 to 8** make the core. After day 8 the core is complete.
- **Day 9** is the first day whose evidence chips records itself, with the build of day 8.
- **Days 9 to 28** are plugins. You can leave each one out of a build.

---

## Part 1: the core

### Day 1. The fingerprint of a file
You learn how a short number can stand for a whole file, and why one changed byte changes all of it.
- **Requirement:** `chips hash <file>` prints the SHA-256 of the exact bytes of the file.
- **Cases:** an empty file; the text `abc`, with its published answer; one changed byte; Windows
  line ends; a missing file ends with 3; `--help`.
- **Judge:** `sha256sum`, and the published test values. For memory: a file of 1 GiB, with less than
  64 MiB used. For devices and pipes: chips ends with 3 at once.
- **New words:** fingerprint, hash, line end.
- **Needs:** day 0.

### Day 2. One fingerprint for many files
You learn why a list must have one order and one form before you hash it.
- **Requirement:** `chips hash-list <file>...` gives one fingerprint for many files. It depends on
  their names and bytes, and not on the order in which you name them.
- **Cases:** two orders give one answer; a renamed file changes it; two files that swap their
  content change it; bytes that move from one file to the next change it; a name that is there two
  times is refused.
- **Judge:** `sha256sum --text`, which writes the same list, and `sha256sum` again over that list.
- **Proof:** two different lists of files never become the same text for chips to hash. Kani proves
  it for one line: when two texts are the same, their first lines are of the same file. Take that
  line away from both, and do it again until both texts are empty.
- **New words:** lens, proof, proof tool.
- **Needs:** day 1.

### Day 3. Is this signature good?
You learn that a signature ties a person to exact bytes, and that chips never needs the private key.
You sign with `ssh-keygen`. chips only checks.
- **Requirement:** `chips verify <file> <signature> <signers> <purpose>` says yes only when a listed
  person signed exactly these bytes for exactly this purpose.
- **Cases:** a good signature; one changed byte; a signer who is not listed; a signature for another
  purpose; a forged name; a signature that chips cannot read ends with 3, not 1.
- **Judge:** `ssh-keygen -Y verify`. chips never says yes when `ssh-keygen` says no.
- **New words:** key, purpose, signature, signer.
- **Needs:** day 1.

### Day 4. Read a requirement
You learn what chips asks of a document: an id, a title, and a statement that can be true or false.
- **Requirement:** a document without exactly one id is refused, and the message names the file and
  the line.
- **Cases:** a good document; no id; two ids; a header that does not end; text after the header that
  looks like a header.
- **Judge:** PyYAML, which must find the same id and title. For the refusals, the cases, with
  answers written by a person or a model that is not the builder.
- **Proof:** no line of up to 32 bytes, however broken, makes the two steps of the reader crash, and
  no wrong id passes.
- **New words:** header, id.
- **Needs:** day 1.

### Day 5. An item of evidence
You learn that a verdict means nothing without its source.
- **Requirement:** `chips evidence` writes one item of evidence. It names the tool, its version, the
  verdict, the requirement and the build. With one of them missing it is not evidence.
- **Cases:** a full item; each value missing in turn; a verdict that is not `pass` or `fail`; a
  value with a line end in it; a changed requirement and a changed build.
- **Judge:** `sha256sum` for the two fingerprints, and PyYAML, which must find the same values. For
  the refusals, the cases.
- **Proof:** no value can add a line, or change another line, in the written item.
- **New words:** evidence.
- **Needs:** days 1 and 4.

### Day 6. The receipt
You learn to tie three things together: what was asked, what was shown, and the exact build.
- **Requirement:** `chips receipt` writes a receipt only when the requirement, the build and the
  evidence agree, and the verdict is `pass`. The same input always gives the same bytes. A changed
  lens changes nothing.
- **Cases:** a good receipt; evidence for another requirement; evidence for another build; evidence
  that says `fail`; two of them at one time, and both are named; evidence that somebody changed by
  hand, for each line.
- **Judge:** `sha256sum` for each fingerprint, PyYAML, and `tail` with `cmp`, which must find the
  evidence again.
- **Proof:** what chips reads from a line of evidence is what chips wrote there.
- **New words:** receipt.
- **Needs:** days 1, 4 and 5.

### Day 7. Sign the receipt
You learn why the signed bytes, the stored bytes and the bytes on the screen must be the same bytes.
- **Requirement:** a person signs the full receipt with their own tool. chips says yes only when a
  listed person signed exactly these bytes as a receipt. Then it shows who signed what. chips never
  asks for the key.
- **Cases:** a signed receipt passes; a changed receipt fails; a signature from another receipt or
  for another purpose fails; a file that is not a receipt has no answer, also with a good signature.
- **Judge:** `ssh-keygen -Y verify` on the stored file, and a count of how often chips opens the
  receipt.
- **Needs:** days 3 and 6.

### Day 8. Is it still true?
You learn the question that chips exists for: is a promise of the past still true for the files of
today?
- **Requirement:** a receipt is current only when the requirement, the build and the signature all
  still agree with it. When one does not, chips names it. Time alone changes nothing.
- **Cases:** nothing changed; the requirement changed; the build changed; the signer was removed;
  two things changed and both are named; a receipt that somebody changed to fit the new build.
- **Judge:** `sha256sum` and `ssh-keygen`, on each good case and on random sets of files.
- **Proof:** chips says yes only when the requirement, the build and the signature all agree. The
  proof tool takes the answer about the signature as given.
- **New words:** current.
- **Needs:** day 7.

**The core is complete.** Stop here. A person must read all of it, and the outside checks must run
on all of it. No person has read it yet: only AI models have. Days 9 to 20 are built all the same.
Each later day carries an error from here with it.

---

## Part 2: a whole repository

### Day 9. Find each requirement *(first day that chips records)*
You learn to walk a folder and give the same answer on each computer.
- **Requirement:** chips finds each document below `docs/` one time. Two documents with one id are
  an error. A lens is tied to its document and is not a requirement.
- **Cases:** nested folders; a lens for a document that is not there; a duplicate id names both
  files; an ignored folder; an empty repository is not a pass.
- **Needs:** days 4 and 8.

### Day 10. The lock
You learn to keep the receipts of a repository in files that Git can merge.
- **Requirement:** one file for each requirement. A save with no change writes no byte.
- **Cases:** two saves; a deleted requirement; a damaged receipt is named and is never skipped.
- **New words:** lock.
- **Needs:** days 6 and 9.

### Day 11. Find the test of a requirement
You learn to tie a test to a requirement with a tag that a person can see. Gherkin comes first,
because everyone can read it.
- **Requirement:** a tag on a scenario names the requirement that the scenario is for. A tag that
  names nothing is an error.
- **Cases:** a tagged scenario; a tag on the whole feature; an unknown id; a tag inside a comment.
- **Judge:** the parser of Cucumber. When it reads a file, chips sees the same scenarios and tags.
- **New words:** scenario, tag.
- **Needs:** day 9.

### Day 12. Take the verdicts of a run
You learn to take a verdict from a test tool, and not to run the tests yourself.
- **Requirement:** `chips verdicts` prints `pass` for a requirement only when the report says that
  each of its scenarios ran and passed. Since day 27, `chips check-run` uses this output too. A
  skipped test is not a pass.
- **Cases:** all pass; one fails; one is skipped; one is missing from the report; an empty report.
- **Judge:** Reqnroll, which runs scenarios and writes two reports. chips reads one of them, and the
  other one must agree.
- **New words:** attempt, report.
- **Needs:** days 5 and 11.

### Day 13. The gate
You learn to turn the signed receipts into one yes or no before a release. The gate does not read
the tests or the report of day 12.
- **Requirement:** each requirement has a current receipt, or the gate says no. The gate uses no AI
  and no network.
- **Cases:** all good; no receipt; an old receipt; no signature; an empty repository; the same
  findings in the same order each time.
- **Judge:** `sha256sum` and `ssh-keygen`, on random repositories.
- **New words:** finding, gate.
- **Needs:** days 8 and 10.

### Day 14. The dictionary
You learn to check words with no AI: the dictionary says which word to use, and which not.
- **Requirement:** for each document, chips names each word that the dictionary tells us not to use,
  and gives the right word. This is a warning, and it never changes the gate.
- **Cases:** a good document; a wrong word; a wrong word in a block of code; a wrong word inside a
  longer word; one word with two meanings is an error.
- **Judge:** `grep`, on random repositories, and a parser of Markdown on our own documents.
- **Needs:** days 9 and 13.

---

## Part 3: more languages

### Day 15. Rust tests
You learn to read the code of another person, and to know what in it is code.
- **Requirement:** a tag in Rust code counts only where the code is code, and not text in a string
  or a comment.
- **Cases:** a tag on a test; a tag in a string; a tag in a comment; a tag with no test after it.
- **Judge:** the parsers `proc-macro2` and `syn`, on random files and on the code of many public
  crates.
- **Needs:** day 11.

### Day 16. .NET tests
You learn to read strings that have code in them, and to find a name in another file.
- **Requirement:** the same as day 15, for C# attributes. The id can be in a constant.
- **Cases:** a tag with a string; a tag with a constant from another file; two constants with one
  name; a string with code in it.
- **Judge:** Roslyn, the compiler of C#, on random files and on the code of other people.
- **Needs:** day 15.

### Day 17. Python tests
You learn to read code where the space at the start of a line has a meaning.
- **Requirement:** the same as day 15, for pytest markers. A marker on a class is for each test in
  the class.
- **Cases:** a tag on a test; a tag on a class; a test after the end of a class; a line end in
  brackets.
- **Judge:** the parser that comes with Python, on random files and on the library of Python.
- **Needs:** day 15.

---

## Part 4: when the answer is "not yet"

### Day 18. The waiver
You learn to say "we know, and we accept it until this date".
- **Requirement:** a waiver names one requirement, a reason and a last date, and a person signs it.
  It ends when that date is past, or when the requirement changes. The gate of day 13 does not
  change: a second gate takes waivers too.
- **Cases:** a good one; the last date itself; the date after; a changed requirement; no reason; a
  signature of a receipt under a waiver.
- **Judge:** `sha256sum`, `ssh-keygen` and the calendar of Python, on random repositories.
- **New words:** waiver.
- **Needs:** days 10 and 13.

### Day 19. The debt
You learn the difference between "we cannot show it yet" and "we shipped less than we promised".
- **Requirement:** a debt names what is owed and when it is due. A debt past its due date stops the
  full gate, which also takes waivers. The hook grows here: [a gate question can add a
  finding](epics/debt/decisions/DD-gate-questions-only-add.md), and it can take nothing away.
- **Cases:** before the due date; the date itself; after it; a debt for a requirement that is gone;
  a folder that this build does not know.
- **Judge:** `sha256sum`, `ssh-keygen` and the calendar of Python, on random repositories.
- **New words:** debt, gate question.
- **Needs:** day 18.

### Day 20. The approval
You learn that a person says yes to exact text, and that a new text needs a new yes.
- **Requirement:** an approval ends when the requirement or one of its tests changes. The full gate
  asks for one for each requirement, as soon as the folder for them is there. The hook grows here:
  [a gate question gets what the gate
  read](epics/approval/decisions/DD-gate-question-gets-what-the-gate-read.md).
- **Cases:** a good approval; a changed document; a changed test; an approval copied from another
  requirement.
- **Judge:** `sha256sum` and `ssh-keygen`, on random repositories with tests in four languages.
- **New words:** approval.
- **Needs:** days 2, 7, 11, 15 to 17 and 19.

---

## Part 5: from the test to the code

### Day 21. Which lines does a test run?
You learn to read a coverage report and keep only the part that matters.
- **Requirement:** the trace of a requirement names each file that its tests ran, the lines, and the
  fingerprint of the file. chips does not know which tests ran: [a person starts one run for each
  requirement](epics/trace/decisions/DD-one-run-for-each-requirement.md).
- **Cases:** one test; two tests that share a file; a file that changed after the trace makes it
  old.
- **Judge:** `cargo llvm-cov` and `sha256sum`, and a second program on random reports.
- **New words:** trace, coverage report.
- **Needs:** days 1, 9 and 20.

### Day 22. What does this change touch?
You learn to read a diff, and to find the tests that a change needs.
- **Requirement:** for a diff, chips names each requirement whose tests run a changed line, with no
  test run.
- **Cases:** a changed line; a line that no test runs; a moved line; an old trace is said to be old.
- **Judge:** `git diff`, and a second program on random changes.
- **New words:** diff, hunk.
- **Needs:** day 21.

### Day 23. Ask the graph
You learn to join what you have, and to say what you do not know.
- **Requirement:** for a file and a line, chips gives the requirements, the tests and the code
  behind it, as JSON. It also names each requirement with no current trace.
- **Cases:** a known line; an unknown file; the same JSON on each computer.
- **Judge:** a JSON reader of another language, and a second program on random repositories.
- **New words:** graph.
- **Needs:** day 21.

---

## Part 6: a second reader

### Day 24. Ask a model
You learn to call an AI model and keep an exact record of what was asked and what came back. The
cases use a false server, so they cost nothing.
- **Requirement:** chips does not show a reply that has no record.
- **Cases:** a good reply; a refused call; a record that cannot be written; a reply that is not in
  the asked form.
- **Judge:** the false server, `sha256sum`, and a second program on random calls.
- **New words:** record, reply, API key.
- **Needs:** day 1.

### Day 25. The audit
You learn to use a model as a reader that raises questions. It never opens the gate.
- **Requirement:** `chips audit-request <folder> <traces> <id> <model>` prints a request with the
  requirement, its tests and its code. You send it with `chips ask`.
  `chips audit <folder> <traces> <audits>` then shows each flag of the model. A flag is a question
  for a person.
- **Cases:** a flag; `no flag`; a reply in another form; a changed requirement, test or file, which
  needs a new audit; each gate with a model that says "no flag", and the gate still says no.
- **Judge:** a second program on random repositories and replies, and `cmp` for the request.
- **No proof:** no gate reads the audits, so there is no small function to prove. [The
  decision](epics/audit/decisions/DD-gates-do-not-read-audits.md) says why.
- **New words:** audit, flag.
- **Needs:** days 20, 21, 23 and 24.

### Day 26. chips checks chips
You learn to read the whole chain, from the fingerprint of day 1 to the person who signed.
- **Requirement:** `chips chain <folder> <build> <signers> <id>` shows each file, each fingerprint
  and the signer behind the yes for one requirement. When there is no yes, it shows the findings of
  the gate for it. `chips gate` says yes exactly when `chips chain` says yes for each id.
- **On chips itself:** the gate says no on this repository until a person signed a receipt for each
  requirement, for one build. That yes is only worth something when each verdict is true for that
  build, and the gate cannot see that. A person can check each receipt with only `sha256sum`, `grep`
  and `ssh-keygen`.
- **Cases:** the full chain; each part broken alone; more than one broken part; a broken part of
  another requirement, which changes nothing; each file that the gate refuses.
- **Judge:** `sha256sum`, `ssh-keygen` and a second program on random repositories. It also compares
  the chain of each id with the gate.
- **No proof:** the comparison has its proof since day 8, and this day adds no second one.
- **New word:** chain.
- **Needs:** each day before it.

### Day 27. The verdict and the test run
You learn to compare two records of one event, and to say no when one of them is not there.
- **Requirement:** `chips check-run <folder> <report>` says yes only when the report shows a `pass`
  for each receipt in the lock. Else it names the receipt, and the test that did not pass.
- **Cases:** all agree; each word of day 12; a changed requirement; a receipt with no test; no
  receipt at all; a broken signature, which changes nothing.
- **Judge:** a second program on random repositories and reports. It also compares the answer with
  `chips verdicts` and with the gate.
- **What it does not say:** which program the tests ran, because a report does not name the build.
  The gate still reads no report.
- **New word:** test run.
- **Needs:** days 10 and 12.

### Day 28. A promise that is gone
You learn to ask about a thing that is not there any more, and why a count is not enough.
- **Requirement:** `chips lost <before> <after>` says yes only when each requirement and each debt
  of the first folder is in the second one too. Else it names each one that is gone.
- **Cases:** a requirement that is gone; a debt that is gone; both; one gone and one new, with the
  same count; another path or other words, which change nothing; another id; a folder that chips
  refuses, in the first place, in the second and in both.
- **Judge:** `comm` on two lists of `chips find`, and a second program on random pairs of
  repositories.
- **What it does not say:** if somebody wanted the change, and if the words of a promise became
  weaker.
- **Needs:** days 9 and 19.

---

## After day 28

More plugins, in no order yet. Each one answers a question:

- **How each promise is shown:** which requirements have no test, and did somebody decide that?
- **Code with no promise:** which code does no requirement explain?
- **The rules of the gate:** did a change also change who can sign, or the checks?
- **Reports of other test tools:** did the tests in Rust, C# or Python pass?
- **A planted mistake:** the model raised no flag. Is all good, or did it not look?
- **The life of a decision:** did a later decision replace this one?
- **One list of checks:** do the developer and the pipeline run the same checks?
- **Notes for AI agents:** how does an AI agent learn to ask chips before it changes the code?

An idea for the website: a console in which the real chips runs. Rust can compile this repository to
WebAssembly, and the page gives it a small project in memory. A visitor asks the gate, changes one
byte, and asks again. The console is then the same program, so it cannot give another answer.

## Decided

- **A. Where does SHA-256 come from?** The crate `sha2`, version 0.11, as the one dependency of day
  1. Our own SHA-256 code would be more to trust, not less.
- **B. What does an id look like?** A short name that says the requirement, such as
  `RQ-list-order-is-bytes`, which is also the file name. [The
  decision](epics/foundations/decisions/DD-ids-are-short-names.md) says why.
- **Where are the requirements?** In [the epics](epics/README.md), in the form that chips learns to
  read from day 4 on. Each day brings its own.
- **Where are the explanations?** In the folder `lenses` of each epic, apart from the requirements.
  [The decision](epics/foundations/decisions/DD-lenses-have-their-own-files.md) says why.
- **How do we write?** By the writing rules of ASD-STE100, with [our own
  dictionary](dictionary/README.md). [The
  decision](epics/foundations/decisions/DD-write-in-simplified-technical-english.md) says why.
- **Who writes the code?** A small AI model writes the code of the example build. It does one day at
  a time, from the puzzle and the cases. A better model or a person can replace it, against the same
  cases. [CONTRIBUTING](../CONTRIBUTING.md) has the rules.
- **Where do we use proofs?** On days 2, 4, 5, 6 and 8: small logic. There a wrong "yes" is
  dangerous, and examples can miss the bad input. Not on day 1, because `sha2` does that work and
  `sha256sum` is the better check.
- **Which signatures?** SSH signatures with Ed25519 keys, checked with the crate `ed25519-dalek`.
  [The epic](epics/signature/README.md) has the three decisions.
- **Which proof tool?** Kani 0.69.0, on Linux. It passed a trial on 2026-12-30, with throwaway code
  for day 2. It accepted the right code. It found each of three planted mistakes: a name with a line
  end, a line with no line end, and two names that become one. The proofs of short names took 20
  seconds or less. With a fingerprint of 64 characters and names of up to 32 bytes, the right code
  took 38 seconds.
- **What does Kani ask of the code?** Small functions that write byte by byte into a buffer that the
  caller gives. It gave no answer in 60 to 170 seconds for a `Vec` that grows, a chain of iterators,
  or a whole list of files. So we prove one small step, and say in words why the step is enough.
- **C. What form does the receipt have?** Plain `name: value` lines, decided on 2026-12-30. Then the
  core needs no JSON reader, and the file that you sign is the file that you read. The older chips
  keeps JSON. [The decision](epics/receipt/decisions/DD-receipt-is-plain-lines.md) says why.
- **How does a player see their progress?** In their own fork, decided on 2026-12-30. The pipeline
  of the fork has one job for each day, and the website reads the result from GitHub. So there is no
  database and no login. A player can cheat in their own fork, so this is progress and not proof.
  Without a fork, a player marks a day. The website says "marked" and not "solved".
- **Where do the players work?** In a repository of their own, chips-play, decided on 2026-12-31. It
  has a history without answers, so one click makes a good fork. In the repository chips,
  `play/make.sh` fills it.
