---
id: RQ-tests-takes-one-folder
title: Tests Takes One Folder
---
`chips tests` takes the name of exactly one folder. With no name or with more names it is a wrong
command line, except for `chips tests --help`. When the command line is wrong, chips ends with 2, and
standard error shows `chips tests <folder>`.
