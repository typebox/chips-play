# Requirements and decisions

An epic is one subject of chips. It has its own folder:

| In the folder | What it holds |
|---|---|
| `README.md` | What the epic is for |
| `requirements/` | What must be true, one file for each requirement |
| `decisions/` | What we chose, and the reason |
| `lenses/` | Each document explained to three readers: why, engineer and business analyst |

A folder that would be empty is not there. The id of a document does not name its epic, so a
document can move to another epic and keep its id.

| Epic | Day | What it is for |
|---|---|---|
| [The Command Line](command-line/README.md) | 0 | How chips talks to a person and to a script: the exit codes, the messages and the help. These requirements are true of each command. |
| [The Fingerprint of a File](file-fingerprint/README.md) | 1 | One file gets one short text that changes when the file changes. All that chips says later stands on this. |
| [One Fingerprint for Many Files](file-list/README.md) | 2 | A set of files, such as a release, gets one fingerprint. It depends on each name and on each byte. |
| [The Signature](signature/README.md) | 3 | A signature ties a person to exact bytes. chips checks a signature, and says which person made it. |
| [The Requirement](requirement/README.md) | 4 | A requirement has one id, one title and a statement. chips reads them, and refuses a document that is not clear. |
| [The Evidence](evidence/README.md) | 5 | An item of evidence holds the verdict and the tool that a person typed, with the fingerprints of one requirement and one build. No value in it can change another one. |
| [The Receipt](receipt/README.md) | 6, 7 | A receipt holds the verdict `pass` that a person typed for one exact requirement and one exact build. chips writes it only when the requirement, the build and the evidence agree. A person signs it, and chips checks who signed what. |
| [The Current Receipt](current-receipt/README.md) | 8 | A person signs a receipt, and the files can change after that. chips compares the receipt with the files of today, and names each point that does not agree. |
| [Find the Requirements](find-requirements/README.md) | 9 | A repository has many documents in many folders. chips finds each requirement one time, and gives the same list on each computer. |
| [The Lock](lock/README.md) | 10 | A repository keeps its receipts in one folder, with one file for each requirement. Git can merge it, and chips reads all of it before it writes. |
| [Find the Tests](find-tests/README.md) | 11 | A requirement says what must be true, and a test shows it. A tag in the test names the requirement, and chips lists each requirement with its tests. |
| [Take the Verdicts](take-verdicts/README.md) | 12 | A test tool runs the tests and writes a report. chips reads the report, and prints a verdict for each requirement that has a Gherkin scenario. It is `pass` only when the report says that each of these scenarios passed. |
| [The Gate](gate/README.md) | 13 | Before a release, one question matters: does each requirement have a current receipt for this build? chips says yes, or names each requirement that stops the release. |
| [The Words](words/README.md) | 14 | Two words for one thing make a reader ask if there are two things. chips names each word that the dictionary does not want. |
| [Find the Rust Tests](find-rust-tests/README.md) | 15 | A test in Rust can show a requirement too. Its tag is a line of code, and chips takes it only where Rust reads code. |
| [Find the .NET Tests](find-dotnet-tests/README.md) | 16 | A test in C# can show a requirement too. Its tag is an attribute, and its id can be in a constant. |
| [Find the Python Tests](find-python-tests/README.md) | 17 | A test in Python can show a requirement too. Its tag is a marker of pytest, on the test or on its class. |
| [The Waiver](waiver/README.md) | 18 | A person can accept that a requirement has no receipt yet. This is in a signed file, with a reason and a last date. |
| [The Debt and the Full Gate](debt/README.md) | 19 | A team can ship less than it promised and write down what it owes. When the due date is past, the full gate says no. |
| [The Approval](approval/README.md) | 20 | A person signs the fingerprints of a requirement and of its test files. When one of them changes, the full gate says no until a person signs again. |
| [The Trace](trace/README.md) | 21 | Which lines of the program do the tests of a requirement run? chips reads it from a coverage report, and says when the answer is old. |
| [The Change](touched/README.md) | 22 | Which requirements does this change touch? chips compares a diff with the traces, and runs no test. |
| [The Graph](graph/README.md) | 23 | Which requirements are behind this line? chips joins requirements, tests and traces, and answers in a form for other programs. |
| [The Call of a Model](ask/README.md) | 24 | chips sends one request to an AI model, and keeps the exact bytes of both sides. It never shows a reply that has no record. |
| [The Audit](audit/README.md) | 25 | An AI model compares a requirement with its tests and its code, and raises flags. A flag is a question for a person, and no gate reads it. |
| [The Chain](chain/README.md) | 26 | What stands behind the yes for one requirement? chips shows each file, its fingerprint and the signer, or the findings of the gate. |
| [The Receipt and the Test Run](check-run/README.md) | 27 | The receipt says `pass`. Did the test tool say so too? chips compares each receipt with the report, and names each point that does not agree. |
| [The Promise That Is Gone](lost/README.md) | 28 | The gate cannot ask about a requirement that is not there any more. chips compares two folders, and names each requirement and each debt that is gone. |
| [Foundations](foundations/README.md) | all | The choices for all of chips and for this repository: who the judge is, what is in a build, and how we write. |
