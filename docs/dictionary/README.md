# The dictionary

These are the words with a special meaning in chips. Each one has one meaning, and each meaning has
one word. All epics share them, so the dictionary is not in an epic.

`term` is the word, and `day` is the day that needs it first. The line **Do not use** gives the
words that we do not write for this meaning. A word comes here on its day, and not before.

| Word | Day | Meaning |
|---|---|---|
| [answer](answer.md) | 0 | What chips says when its work is done: yes, no, or a value such as a fingerprint. When chips cannot do the work, there is no answer. |
| [API key](api-key.md) | 24 | A secret text that a service gives to a person. Who has it can use the service, and that person pays. |
| [approval](approval.md) | 20 | A signed file in which a person says yes to the exact text of a requirement and of its test files, if it has any. It ends when one of them changes. |
| [attempt](attempt.md) | 12 | One start of a test, or of one row of its examples. A tool can start it again when it did not pass, and that is a second attempt. |
| [audit](audit.md) | 25 | A record in which an AI model compared one requirement with its tests and its code. It raises flags, and it decides nothing. |
| [build](build.md) | 0 | A program that you can run, as its exact bytes. A build of chips has a list of plugins. |
| [builder](builder.md) | 0 | The person or the AI model that writes the code of a day. |
| [case](case.md) | 0 | One test of a build from outside: files and arguments go in, output and an exit code come out. |
| [chain](chain.md) | 26 | All that a yes for one requirement stands on: the requirement, the build, the receipt, its signature, the signer and the list of signers. Nothing in the chain protects the list. |
| [core](core.md) | 0 | The part of chips that you must trust. It is the crate `chips-core`. |
| [coverage report](coverage-report.md) | 21 | The file in which a tool writes how often each line of a program ran. It is not the report of a test tool, which says what happened to each test. |
| [current](current.md) | 8 | What a receipt is when the requirement, the build and the signature all still agree with it. A waiver is current when the requirement, the signature and the last date agree. A trace is current when its tests and its files did not change. |
| [day](day.md) | 0 | One step of this repository: a puzzle, its cases, and the code that passes them. |
| [debt](debt.md) | 19 | A file that says what the team still owes for a requirement, and when it is due. After that date, the full gate says no. |
| [decision](decision.md) | 0 | A document that says what we chose, and the reason. |
| [diff](diff.md) | 22 | A text that says how files change: which lines go away, and which lines are new. `git diff` writes it. |
| [epic](epic.md) | 0 | One subject of chips, with its own folder of documents. |
| [evidence](evidence.md) | 5 | A verdict with its source: the tool, its version, the exact requirement and the exact build. A person types the verdict, the tool and the version. chips does not check that they are true. |
| [finding](finding.md) | 13 | One thing that makes the gate or `chips check-run` say no. It has the id of a requirement, a word for the point that is wrong, and a reason or the place of a test. |
| [fingerprint](fingerprint.md) | 1 | The SHA-256 of some bytes, as 64 characters. The same bytes always have the same fingerprint. |
| [flag](flag.md) | 25 | One reason for a doubt, from an audit. It is a question for a person. |
| [gate](gate.md) | 13 | The question before a release, with yes or no as its answer: does each requirement have a current receipt for this build? The gate of day 18 also takes a current waiver. The full gate of day 19 also asks for late debts, and since day 20 for approvals. |
| [gate question](gate-question.md) | 19 | A question that a part of a build adds to the full gate. It can add a finding, or a line to a yes. It can take nothing away. The debt and the approval are two gate questions. |
| [graph](graph.md) | 23 | Each requirement together with its document, its tests and the lines of code that they ran. chips makes it again for each question, and keeps no copy of it. |
| [hash](hash.md) | 1 | To take the fingerprint of bytes. |
| [header](header.md) | 4 | The lines at the start of a document, between two lines `---`. They hold the id and the title. |
| [hunk](hunk.md) | 22 | One part of a diff: some lines of one file that follow each other, before and after the change. It starts with a line `@@`, which says where the lines are. |
| [id](id.md) | 4 | The short name of a document. It never changes, and no other document has it. |
| [judge](judge.md) | 0 | The tool or the person that gives a verdict. chips is never the judge, and the builder is never the judge. |
| [key](key.md) | 3 | Two numbers that belong to one person. The person signs with the private key and keeps it secret. Each other person checks with the public key. |
| [lens](lens.md) | 2 | An explanation of one document for one reader. It never changes the document. |
| [line end](line-end.md) | 1 | The character or characters that end a line of text: `\n`, `\r`, or the two together. |
| [lock](lock.md) | 10 | The folder `chips.lock` of a repository. It holds the last saved receipt of each requirement that has one, with one file for each. |
| [plugin](plugin.md) | 0 | A part of a build that adds one feature. |
| [proof tool](proof-tool.md) | 2 | A program that looks for an input that makes a statement false. When there is none up to the set size, the statement has a proof. |
| [proof](proof.md) | 2 | The answer of a proof tool for each input up to a set size, and not only for some examples. |
| [purpose](purpose.md) | 3 | The word that says what a signature is for, such as `release`. It is a part of the signed bytes. |
| [puzzle](puzzle.md) | 0 | The text that teaches a day and says what to make. |
| [receipt](receipt.md) | 6 | A text that ties one requirement, one build and the evidence with the verdict `pass` together. |
| [record](record.md) | 24 | The folder that chips keeps of one call of a model: the exact request, the exact reply and their fingerprints. |
| [reply](reply.md) | 24 | What comes back from a call of a model. It is not an answer, because chips does not say that it is true. |
| [report](report.md) | 12 | The file that a test tool writes about one run: which tests ran, and what happened to each one. |
| [requirement](requirement.md) | 0 | A document with one statement that is true or false. |
| [rule](rule.md) | 0 | What a person or a builder does when they work on this repository. |
| [scenario](scenario.md) | 11 | One test in the language Gherkin: a name, and steps that start with words such as `Given` and `Then`. |
| [signature](signature.md) | 3 | Some bytes that only the private key of a person can make, for exact bytes and one purpose. |
| [signer](signer.md) | 3 | A person whose public key is in the list of signers. |
| [tag](tag.md) | 11 | A mark on a test that names the requirement that the test is for. It does not say that the test runs or passes. In a file of Gherkin it is a word with `@` before it, such as `@RQ-one-door`. In Rust it is the attribute `#[requirement("RQ-one-door")]`, and in C# the attribute `[Requirement("RQ-one-door")]`. In Python it is the marker `@pytest.mark.requirement("RQ-one-door")`. |
| [term](term.md) | 14 | A word with a special meaning, with its own file in the dictionary. The file has the meaning and the words that we do not write for it. |
| [test run](test-run.md) | 27 | One time that a test tool runs tests, from the start to the end. A report is about one test run. |
| [trace](trace.md) | 21 | A text that names the files and the lines that the tests of one requirement ran, with the fingerprint of each file. It is old when one of these files or a test changed. |
| [verdict](verdict.md) | 0 | What a judge says about a requirement: `pass` or `fail`. |
| [waiver](waiver.md) | 18 | A file in which a person accepts that a requirement has no current receipt. It names the requirement, a reason and a last date, and it has a signature. |
