# An introduction to chips

Think of a shop that sells chips. A sign on the wall says: "We fry only in plant oil."

A guest who eats no meat asks: "Is that still true today?"

The owner read the label on the oil last month, and it was plant oil. But since then, a new can of
oil came. Did somebody read that label too? The owner thinks so. Nobody wrote it down.

The people who make a computer program have the same problem. They promise things too, such as
"nobody gets in with a wrong password". Somebody tests the promise, and all is well. Then the
program changes, week after week. Is the promise still true? People think so.

**chips is a computer program that keeps a signed note for each promise.** We call that note a
**receipt**. It says what was promised, what the test said, and for which version of the program.
When somebody later changes the promise or the program, chips says: "This receipt is old. Test
again."

In the shop, the promise is the sign. The test is to read the label. The program is the can of oil.
And the receipt is the note that nobody wrote: "I read the label of this can", with a name under it.

chips does not do the test. A person must still read the label, and chips cannot know if that person
told the truth. But it knows which promises somebody must test again, and it does not forget one.

That is the idea. The rest of this page says the same with more details.

## The idea, step by step

| The question | In the shop | In chips |
|---|---|---|
| What did we promise? | The sign on the wall | A **requirement**: a small document that says one thing that must be true |
| Who looked, and what did they find? | "I read the label. It is plant oil." | **Evidence**: what was used for the test, and the result. The result is "pass" or "fail", and we call it the **verdict** |
| What did they look at? | This sign, and this can of oil | Two **fingerprints**: one of the requirement, and one of the program |
| Who says so? | The name under the note | The receipt has all of this, and a person gives it a digital **signature** |
| Is it still true today? | Is it the same sign, and the same oil? | One answer: yes or no |

A **fingerprint** is a short code that a computer makes from a document or from a program. The same
document always gives the same code. Change one letter, and the code is different. So chips can see
a change without reading all of it.

The last step is the important one. chips makes the two fingerprints again, and compares them with
those in the receipt. When one of them is different, chips says no, until somebody tests again and
signs a new receipt.

Before a team gives a new version to its customers, it can ask chips about all promises at the same
time. This question is the **gate**. One "no" is enough to stop.

Three things are always true:

- **chips is never the judge.** The test gives the result, and a person writes it down. chips
  compares and remembers.
- **"I do not know" is not "yes".** When chips cannot do the work, it says so, and not that all is
  well.
- **You can check chips.** Other programs make the same fingerprints, and they can check each
  signature too.

## What a yes does not say

When chips says yes, this is what you know. For each promise, a person on your list signed that the
result was "pass". And since then, nobody changed the promise or the program. That is much, but it
is not all that you want to know:

- **It does not say that there is a test.** The gate reads only the receipts. Other commands of
  chips show which promises have no test.
- **It does not say that the test passed.** A person types "pass". `chips check-run` can compare
  that with the report of some test tools. But the gate does not ask for it.
- **It does not say that the test used this program.** chips takes the fingerprint of the file that
  you name.
- **It does not say that the person was careful.** A person can sign and not read.

So a yes shows who answers for each promise, and for which version. That person must look at the
tests. chips cannot do that for them.

## A tool, and a course

chips is a tool, and this project is also a course. In the course, you write chips yourself, one
**day** at a time. There is a finished example of each open day. It is not ready yet, so do not use
it for real work. [The plan](plan.md) has the days to come.

- **Do you write no code?** [The website](https://typebox.github.io/chips/follow/) tells you each
  day without code.
- **Do you write code?** The example is in the repository chips. In the repository chips-play, you
  write that code yourself. Start with [day 0](../days/00-the-empty-tool/README.md).

You know the idea of chips now, and you can stop here. The rest of this page is for people who want
to work with it.

## The same idea for a programmer

One exact version of a program, byte for byte, is a **build**. Most teams have the parts of an
answer: the promise, the test and its result. But the parts are not tied together. Perhaps the
promise changed after the test, or the test ran on another build. In chips, the receipt holds two
fingerprints: the one of the requirement, which is the business rule, and the one of the build. The
build is the file that you ship, and not the source code. So a change of the code ends a receipt
when the build changes. The approval of day 20 and the trace of day 21 take the fingerprints of
source files: the tests, and the code that they ran.

Do you know a programming language with static types? There, a tool stops you when two parts of the
code do not agree. You can think of chips as static types for business requirements. It stops a
release when the requirement or the build is not the one that a person signed for.

`chips check` gives the answer for one receipt, and `chips gate` gives it for each requirement of a
repository.

A signature comes from a private key, which only that person has. Each person who has the public key
can check it. Change one byte of the receipt, and the signature is not good any more. It is in a
second file, next to the receipt. chips checks signatures, but it never makes one and never sees a
private key. So a person signs with another tool. We use `ssh-keygen`, because most computers
already have it. And `sha256sum` gives the same fingerprints as chips.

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

- **The receipt.** Days 1 and 2 make fingerprints, and day 3 checks signatures. Day 4 reads one
  requirement, day 5 writes one item of evidence, and day 6 ties them to one build in a receipt. Day
  7 says who signed the receipt, and day 8 says if it is still true today.
- **A whole repository.** Day 9 finds each requirement, and day 10 keeps the receipts in one place.
  Day 11 finds the tests of each requirement, and day 12 takes their verdicts from a report. Day 13
  is the gate: one yes or no for all of them. Day 14 looks for words that the dictionary does not
  want.
- **Tests in other languages.** Day 15 finds the tests of a requirement in Rust code, day 16 finds
  them in C#, and day 17 in Python.
- **What people decide.** Day 18 is a second gate. It also takes a waiver, in which a person accepts
  for some time that a requirement has no current receipt. Day 19 is the full gate. It also stops
  for a debt, in which the team wrote what it still owes, when that debt is past its due date. Day
  20 adds the approval, in which a person says yes to the exact text of a requirement and its tests.
  It ends when one of them changes.
- **A change of the program.** Day 21 reads which lines of the program the tests of a requirement
  ran, and says when that list is old. Day 22 reads a change, and names each requirement whose tests
  ran a line that changes. Day 23 joins all of this: for one line of a file, it names the
  requirements behind it, with their tests.
- **An AI model as a reader.** Day 24 sends one question to an AI model and keeps a record of both
  sides. It is the only part of chips that uses the network. Day 25 makes a question about one
  requirement, its tests and its code, and shows each doubt of the model as a flag. A flag is a
  question for a person, and no gate reads it.
- **Behind the yes.** Day 26 shows what stands behind the yes for one requirement: each file, its
  fingerprint and the signer. Day 27 compares each receipt with the report of the test tool. A
  person can do that before they sign.
- **What is gone.** The gate asks only about what is there. Day 28 compares two states of one
  repository, and names each requirement and each debt that is in the older state only.

The cases of all days run with one command, `cargo test`. chips can find the tests that are written
in Gherkin, but its own cases are not in that language. So people still check two things: that each
requirement has a case, and that each document is current.

You can solve each day yourself. Start with [day 0](../days/00-the-empty-tool/README.md).
