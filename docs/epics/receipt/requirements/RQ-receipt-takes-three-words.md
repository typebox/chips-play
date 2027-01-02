---
id: RQ-receipt-takes-three-words
title: Receipt Takes Three Words
---
`chips receipt` takes exactly three words, and each one is the name of a file. With another number
of words it is a wrong command line, except for `chips receipt --help`. When the command line is
wrong, chips ends with 2, and standard error shows `chips receipt <requirement> <build> <evidence>`.
