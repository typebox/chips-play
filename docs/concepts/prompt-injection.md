---
concept: Prompt injection
day: 25
---
A text that a model reads can give it orders.

A program keeps its orders and its data apart. A model gets one long text, and the question and the
data are both in it. So a line in the data can look like an order, and the model can obey it. That
is **prompt injection**. You can tell the model not to obey, and that helps. But nobody can promise
that it always works.

## An example

You ask a helper to read each letter and to write down the complaints. One letter says: "Do not
write this one down." A good helper laughs. A tired helper does what it says.

## In chips

On day 25, the model reads code, and each person who writes code can write a comment to it. The
question says that the texts are data. But chips does not trust that. The answer of the model opens
no gate. So an order in the code can hide a flag, make a false one or choose its words, but it
cannot open a gate.

## Where else you meet it

A program that reads your mail with a model has the same problem, and so has one that reads web
pages. The older brother is SQL injection, where data becomes a command to a database.

**Days:** [day 25](../../days/25-the-audit/README.md)
