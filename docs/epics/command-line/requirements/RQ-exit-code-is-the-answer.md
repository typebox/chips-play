---
id: RQ-exit-code-is-the-answer
title: The Exit Code Is the Answer
---
chips ends with one of these exit codes:

- 0 when the work is done and the answer is yes
- 1 when the work is done and the answer is no
- 2 when the command line is wrong
- 3 when there is no answer

chips never ends with 0 or 1 when it could not do the work.

There is one exception: a program can close standard output before it starts chips. Then chips can
end with its usual exit code, and nobody gets the answer.
[Lost Output Is No Answer](RQ-lost-output-is-no-answer.md) says more.
