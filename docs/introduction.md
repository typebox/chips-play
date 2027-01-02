# An introduction to chips

Read this page first. It says what chips is for, and how its documents work together. It needs no
knowledge of the code.

chips is a tool, and this repository is a course in which you write it yourself. There is a finished
example of each open day. It is not ready yet, so do not use it for real work.

**All that this page describes is there today, with one large gap: chips does not see your tests
run.** A person types the result of a test. [What a yes does not say](#what-a-yes-does-not-say)
explains it, and [the plan](plan.md) has the days to come. The example build is in the repository
chips. In the repository chips-play, you write that code yourself.

## The question

Your team ships a program. One exact version of it, byte for byte, is a **build**. Somebody asks:
"You promised that it refuses a wrong password. How do you know that it does, in this version?"

Most teams have the parts of an answer, but the parts are not tied together. The promise is in one
place, the test is in another place, and the result of the test is gone. Perhaps the promise changed
after the test. Perhaps the test ran on another version.

chips ties the promise, the result of its test and the program together. It tells you when the
promise or the program changes.

Do you know a programming language with static types? There, a tool stops you when two parts of the
code do not agree. You can think of chips as static types for business requirements. It stops a
release when the requirement or the program is not the one that a person signed for.

Do you write no code? [The website](https://typebox.github.io/chips/follow/) explains each day
without code.

## The idea

| Step | The question | What chips keeps |
|---|---|---|
| 1 | What did we promise? | A **requirement**: a small document that is true or false |
| 2 | Who checked it, and what did they say? | **Evidence**: the tool, its version and its verdict |
| 3 | For which program? | The **fingerprint** of the exact program: a short text that changes when one byte changes |
| 4 | Who stands behind this? | A **receipt** with all of that. A person signs it, and the **signature** is in a second file |
| 5 | Is it still true today? | One yes or no. `chips check` gives it for one receipt, and the **gate** gives it for a whole repository |

A **verdict** is "pass" or "fail".

Change one byte of the requirement or of the program, and its fingerprint changes. Then the receipt
does not agree any more, and chips says no until somebody checks again. `chips check` does that for
one receipt. The gate does it for each requirement of a repository, and one "no" is enough to stop.

How do you know who made the receipt? The person **signs** it. A signature comes from a private key,
which only that person has. Each person who has the public key can check it. Change one byte of the
receipt, and the signature is not good any more.

chips checks signatures, but it never makes one and never sees a private key. So a person signs with
another tool. We use `ssh-keygen`, because most computers already have it.

Three things are always true:

- **chips is never the judge.** A test runner or a proof tool gives the verdict. A person types it,
  and chips files it. chips cannot know if it is true.
- **"I do not know" is not "yes".** When chips cannot do the work, it says so, and not that all is
  well.
- **You can check chips.** Common tools that know nothing about chips, such as `sha256sum` and
  `ssh-keygen`, must agree with each fingerprint and with each good signature.

## What a yes does not say

A yes of the gate says this: for each requirement, a person on your list signed a receipt with the
verdict "pass". The requirement and the program are still the same, byte for byte. That is much, but
it is not all that you want to know:

- **It does not say that there is a test.** The gate reads the receipts, and it does not look for
  tests. `chips tests` and the commands for Rust, C# and Python show which requirements have no test
  with their tag.
- **It does not say that the test passed.** A person types "pass", the tool and its version.
  `chips verdicts` reads some reports of test tools, but no command compares its answer with a
  receipt.
- **It does not say that the test ran on this program.** chips takes the fingerprint of the file
  that you name.
- **It does not say that the person was careful.** A person can sign and not read.

So today a yes shows who answers for each promise, and for which exact bytes. That person must look
at the tests.

## The documents

The promises are the center of chips, so they are documents that a person can read. There are four
kinds, and each one has one job.

| Kind | Its job | Example |
|---|---|---|
| **Requirement**, `RQ-` | Says one thing that must be true | [The List Is in the Order of the Bytes](epics/file-list/requirements/RQ-list-order-is-bytes.md) |
| **Decision**, `DD-` | Says what we chose, and the reason | [The form of the list is that of `sha256sum`](epics/file-list/decisions/DD-list-follows-sha256sum.md) |
| **Lens** | Explains one document to one reader, and never changes it | [Three lenses for that requirement](epics/file-list/lenses/RQ-list-order-is-bytes.md) |
| **Term** | Gives one word one meaning | [Fingerprint](dictionary/fingerprint.md), and we do not say "checksum" |

They are in folders by subject. A subject is an **epic**:

```text
docs/
  dictionary/               the terms, for all epics
  epics/
    file-list/              one epic
      README.md             what the epic is for
      requirements/         what must be true
      decisions/            what we chose, and the reason
      lenses/               each document, explained to three readers
```

## One requirement, from end to end

This repository grows one **day** at a time. Each day has a puzzle, and **cases** that test the
program: files go in, and an answer comes out. In your own team, your own tests take the place of
the cases.

[This is a full requirement of day 2](epics/file-list/requirements/RQ-list-order-is-bytes.md). It
has an id, a title, and a statement that is true or false.

<!-- show epics/file-list/requirements/RQ-list-order-is-bytes.md -->

[These are its three lenses](epics/file-list/lenses/RQ-list-order-is-bytes.md). They say why, what
an engineer must watch, and what it means for a business analyst.

<!-- show epics/file-list/lenses/RQ-list-order-is-bytes.md -->

1. **The id is also the name of the file**, so each other document can point to it.
2. **The lenses are in a file with the same name**, in the folder `lenses`.
3. **A case shows it.** The case
   [`capital-first`](../days/02-one-fingerprint-for-many-files/README.md#case-capital-first) has a
   file `proves` with this id in it. So you can go from the promise to the test, and back. On the
   website, the page of a requirement names its cases.
4. **An outside tool says what is right.** The expected answer of the case comes from `sha256sum`,
   and not from chips.
5. **A receipt ties them together:** the fingerprint of this file, the verdict, and the fingerprint
   of the program.

The lenses are not in the requirement, and there is a reason. A better explanation must not change
the fingerprint of the promise.

## Write your own

- Give each requirement one subject. When you need "and also", think about two requirements.
- Write what must be true, and not how the code does it.
- Ask: "What would show that this is false?" When there is no answer, it is not a requirement yet.
- Put the reason for a choice in a decision, and the explanation in a lens.
- Look in [the dictionary](dictionary/README.md) before you use a new word.

[CONTRIBUTING](../CONTRIBUTING.md) has all the rules for a change of chips.

## What is there today

This is what each day adds.

Days 1 and 2 make fingerprints, and day 3 checks signatures. Day 4 reads one requirement, day 5
writes one item of evidence, and day 6 ties them to one build in a receipt. Day 7 says who signed
the receipt, and day 8 says if it is still true today. Day 9 finds each requirement of a repository,
and day 10 keeps the receipts in one place. Day 11 finds the tests of each requirement, and day 12
takes their verdicts from a report. Day 13 is the gate: one yes or no for a whole repository. Day 14
looks for words that the dictionary does not want. Day 15 finds the tests of a requirement in Rust
code, day 16 finds them in C#, and day 17 in Python. Day 18 is a second gate. It also takes a
waiver, in which a person accepts for some time that a requirement has no current receipt. Day 19 is
the full gate. It also stops for a debt, in which the team wrote what it still owes, when that debt
is past its due date. Day 20 adds the approval, in which a person says yes to the exact text of a
requirement and its tests. It ends when one of them changes. Day 21 reads which lines of the program
the tests of a requirement ran, and says when that list is old. Day 22 reads a change of the
program, and names each requirement whose tests ran a line that changes. Day 23 joins all of this:
for one line of a file, it names the requirements behind it, with their tests. Day 24 sends one
question to an AI model and keeps a record of both sides. It is the only part of chips that uses the
network. Day 25 makes a question about one requirement, its tests and its code, and shows each doubt
of the model as a flag. A flag is a question for a person, and no gate reads it. Day 26 shows what
stands behind the yes for one requirement: each file, its fingerprint and the signer.

The cases of all days run with one command, `cargo test`. chips can find the tests that are written
in Gherkin, but its own cases are not in that language. So people still check two things: that each
requirement has a case, and that each document is current.

You can solve each day yourself. Start with [day 0](../days/00-the-empty-tool/README.md).
