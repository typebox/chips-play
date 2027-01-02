---
id: DD-lost-takes-folders-and-starts-no-git
title: Lost Takes Folders and Starts No Git
---
A person gives chips two folders. chips does not ask Git for an older commit, and it does not look
if `<before>` is older than `<after>`.

**Why:** chips starts no other program, so its answer comes only from files that you can see. Git
can make the older folder with one command. And the question is good for each two folders, also when
they come from an archive or from another tool. The price is that chips believes you: with a wrong
`<before>`, the answer is about the wrong past.
