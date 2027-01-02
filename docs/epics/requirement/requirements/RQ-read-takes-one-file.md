---
id: RQ-read-takes-one-file
title: Read Takes One File
---
`chips read` takes the name of exactly one file. With no name or with more names it is a wrong
command line, except for `chips read --help`. When the command line is wrong, chips ends with 2, and
standard error shows `chips read <file>`.
