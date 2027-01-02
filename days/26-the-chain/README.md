# Day 26: chips checks chips

The gate said yes, and the release went out. One year later, a fire exit does not open.

"Who said that this door works?" asks the boss.

"The gate did," says Ben.

"I do not ask a gate. Which test was it, for which program? And who signed?"

Ben opens five files and compares the fingerprints. After one hour, Mia asks: "And how do you know
that this list of signers is the right one?"

**Your task**

`chips chain <folder> <build> <signers> <id>` answers one question: what stands behind the yes for
this one requirement? We call all of it the **chain**. The first three words are those of
`chips gate` on day 13.

**Yes:** chips prints these lines, in this order, and ends with 0:

```text
requirement: RQ-one-door
requirement-file: docs/epics/house/requirements/RQ-one-door.md
requirement-sha256: 30a003d1f0b4f4655aa02660c36a0a3b5807521d79e99200c94b3deb6aedaee3
build-sha256: 221dd9a75970db077b86f8a4b7a3ea9645dad8c532e27f8cae0fbd940674fa0f
verdict: pass
tool: door-test
tool-version: 2.1.0
receipt-file: chips.lock/RQ-one-door.txt
receipt-sha256: 71a20d87b93f9b64b3bf5fb31ee9200e52d99b696e4f36b5b04082e88189437c
signature-file: chips.lock/RQ-one-door.txt.sig
signature-sha256: b2216826332e613980685cd88a92a56dbd383624b4fd047d274e13b5a84489ab
signer: ana
signers-sha256: d7a039499f7e644e44b582030e9ae3042aa6a6128e0269dcc36b4a35f0aadb9d
```

- `requirement-file` is the path that `chips find` shows.
- `verdict`, `tool` and `tool-version` are the values of the receipt.
- `receipt-file` and `signature-file` always start with `chips.lock/`, also when `<folder>` has
  another name.
- `signer` is the name as `<signers>` has it.
- Each fingerprint is of the exact bytes of the file. `signers-sha256` is that of `<signers>`.

**No:** chips ends with 1, and standard output stays empty. Standard error has the findings that
`chips gate` has for this id, in the same order:

```text
RQ-one-door: requirement: this is not the requirement of the receipt
RQ-one-door: signature: there is no signature next to the receipt
```

**The other requirements:** chips does not show their findings, and they do not change the answer.
So one chain can be good while the gate says no. But `chips gate` says yes exactly when
`chips chain` says yes for each id.

**The steps**

chips stops at the first step that goes wrong. The first two end with 2, and the others with 3:

1. There are four words. If not, standard error shows `chips chain <folder> <build> <signers> <id>`.
2. `<id>` has the form of an id. If not, there is one line, which starts with `id: `. chips did not
   read a file yet.
3. `chips find` has a list. If not, its messages are the only ones.
4. `<id>` is in that list. If not, there is one line, which starts with `<id>: `. This line is not a
   finding. So none of `requirement:`, `build:`, `signature:` and `receipt:` comes directly after
   `<id>: `.
5. The lock, the signatures, `<build>` and `<signers>` are clear. If not, there are the same lines
   as in `chips gate`.

In step 5, a wrong file of another requirement counts too. Look at the difference: a **finding** of
another requirement means nothing here, and a **file that chips refuses** means that there is no
answer.

`chips chain --help` shows the usage on standard output and ends with 0. When `--help` is one of the
four words, it has no special meaning. In the place of `<id>` it is then a word with a wrong form.

**What the chain must not do**

- It opens each file one time and reads it one time. So do not open a file again to take its
  fingerprint.
- It uses no network, no clock and no other program.

**Is there an easy way to be wrong?**

Write the comparison a second time. It is only a few lines, and all goes well today. What happens
when somebody repairs an error in the gate next year?

**If you write in Rust**

This day is a crate of its own, `chips-chain`. Most of the work is in the build already:

- `chips-gate` has a public function that compares the receipt of one requirement, and functions
  that read the build and the list.
- `chips-lock` reads the lock. But it forgets the bytes of a signature, and it does not give out the
  tool and its version. Add a small public part there, and change no answer of an older day.

**Check it with tools that know nothing about chips**

[Check your program by hand](../README.md#check-your-program-by-hand) says how to start `chips`.
Start these commands in the folder of the repository, in Git Bash on Windows:

```sh
mkdir -p target
rm -rf target/chain
cp -r days/26-the-chain/cases/the-full-chain/files target/chain
cd target/chain
chips chain . app signers RQ-one-door
```

Now check this one receipt without chips. You need only `sha256sum`, `grep` and `ssh-keygen`:

```sh
id=RQ-one-door
file=docs/epics/house/requirements/$id.md
receipt=chips.lock/$id.txt
fingerprint() { sha256sum < "$1" | grep -o '^[0-9a-f]*'; }
grep -x "requirement: $id" $receipt &&
  grep -x "requirement-sha256: $(fingerprint $file)" $receipt &&
  grep -x "build-sha256: $(fingerprint app)" $receipt &&
  grep -x "verdict: pass" $receipt &&
  ssh-keygen -Y verify -f signers -I ana -n chips-receipt -s $receipt.sig < $receipt &&
  sha256sum $receipt $receipt.sig signers
cd ../..
```

When a part is broken, the commands stop there. At the end you see the other three fingerprints of
the chain.

Some things have no case, so check them yourself:

- How often chips opens a file. On Linux, in the folder `target/chain`,
  `strace -f -e trace=openat chips chain . app signers RQ-one-door` shows a line for each open.
  Count the lines with the name of each file.
- A file that chips has no permission to read.
- A very large build.

## New today: ask chips about chips

chips is a program with requirements, like each other program. So ask the gate about the chips that
you made. This works in a copy, and it changes no file of the repository. The key is only for this
try:

```sh
CHIPS_DAY=1 cargo test -p chips --test days
rm -rf target/self
mkdir -p target/self
cp -r docs target/self
[ ! -d chips.lock ] || cp -r chips.lock target/self
cat "$(command -v chips)" > target/self/build
cd target/self
ssh-keygen -q -t ed25519 -N "" -C "" -f key
echo "me $(cat key.pub)" > signers
chips gate . build signers 2> findings.txt
echo "exit code $?"
grep -c . findings.txt
```

**The gate says no, and it is right.** There are hundreds of findings. The repository chips has
receipts, but they are for other builds, and nobody signed them. Your own copy for players has no
receipt at all.

Now make one chain. The first command above ran the cases of day 1 against your build. Did they
pass? Only then is the word `pass` below true:

```sh
id=RQ-hash-is-exact-bytes
file=docs/epics/file-fingerprint/requirements/$id.md
chips evidence $file build pass cargo-test "$(cargo --version | cut -d ' ' -f 2)" > evidence.txt
chips receipt $file build evidence.txt > receipt.txt
cat receipt.txt
chips save . receipt.txt
ssh-keygen -q -Y sign -f key -n chips-receipt chips.lock/$id.txt
chips chain . build signers $id
chips gate . build signers 2> findings.txt
echo "exit code $?"
grep -c . findings.txt
cd ../..
```

One chain is good now, and the gate still says no. The gate says yes when there is a signed receipt
for **each** requirement, for one build. That yes is only worth something when each verdict is true
for that build, and the gate cannot see that. Nobody did this work for chips yet. Day 13 asked when
the yes comes, and this is the answer: when a person does this work. A script could sign all of them
in one minute. The gate would say yes, and it would mean nothing.

Now add one byte to the build, and ask for the chain again:

```sh
printf x >> target/self/build
chips chain target/self target/self/build target/self/signers $id
```

chips ends with 1, and the line starts with `RQ-hash-is-exact-bytes: build: `. It is a new build,
and the work starts again. So do it for a release, and not for each change.

**A chain of trust ends somewhere.** Read it from the front. You believe the verdict because it is
in the receipt. You believe the receipt because a person signed it. You believe the signature
because the key is in the list. And why do you believe the list?

No part of the chain answers that. Who can change the list can add a key, sign all receipts again,
and get a yes. A signature on the list does not help: it needs a second list, and then you ask the
same question again. So each chain ends at a part that you must trust for another reason. [The
decision](../../docs/epics/chain/decisions/DD-chain-ends-at-the-list-of-signers.md) says what chips
does: it makes this part small, and it shows its fingerprint.

**So do this with the list.** Keep it where the author of a change cannot write. Get
`signers-sha256` in another way too, for example from a person on the telephone, and compare the
two.

**What a chain does not say.** It does not say that the test was good, or that the signer read the
receipt. It says who answers for it, for which exact text and which exact program. So it tells you
whom you can ask.

It also does not say that only this person had the key. Who has the private key can sign in that
name. When a key is lost, take it out of the list.

The chain explains the yes of `chips gate`. It does not read waivers, debts or approvals. So
`chips gate-with-waivers` can say yes for a requirement whose chain says no.

**New word:** [chain](../../docs/dictionary/chain.md)

**The idea behind it:** [chain of trust](../../docs/concepts/chain-of-trust.md)

**Requirements of this day**

- [Common Tools Agree With the
  Chain](../../docs/epics/chain/requirements/RQ-chain-agrees-with-common-tools.md)
- [The Chain Agrees With the
  Gate](../../docs/epics/chain/requirements/RQ-chain-agrees-with-the-gate.md)
- [The Answer of the Chain Comes Only From the
  Files](../../docs/epics/chain/requirements/RQ-chain-answer-comes-from-the-files.md)
- [The Chain Has No Answer for Unclear
  Files](../../docs/epics/chain/requirements/RQ-chain-has-no-answer-for-unclear-files.md)
- [The Chain Names the Findings of Its
  Requirement](../../docs/epics/chain/requirements/RQ-chain-names-the-findings-of-its-requirement.md)
- [The Chain Opens Each File One
  Time](../../docs/epics/chain/requirements/RQ-chain-opens-each-file-one-time.md)
- [A Yes of the Chain Shows What Stands Behind
  It](../../docs/epics/chain/requirements/RQ-chain-shows-what-stands-behind-a-yes.md)
- [The Chain Takes Four Words](../../docs/epics/chain/requirements/RQ-chain-takes-four-words.md)

**Decisions of this day**

- [The Chain Ends at the List of
  Signers](../../docs/epics/chain/decisions/DD-chain-ends-at-the-list-of-signers.md)
- [The Chain Is Plain Lines](../../docs/epics/chain/decisions/DD-chain-is-plain-lines.md)
- [The Chain Uses the Comparison of the
  Gate](../../docs/epics/chain/decisions/DD-chain-uses-the-comparison-of-the-gate.md)
