---
id: DD-gates-do-not-read-audits
title: Gates Do Not Read Audits
---
We could let the gate say no when there is a flag. We do not do it, for three reasons:

- A model can give another reply tomorrow for the same request. Then the gate says yes or no by
  chance.
- The model reads the code, and the code can talk to it. Somebody can write a comment that tells it
  to raise no flag.
- A gate with a no for each flag makes people write until the flag goes away, and not until the code
  is right.

So the audits are in a folder that you name on the command line, and no gate has a word for it. This
is safer than a rule in the gate that says "a flag cannot open": what a gate does not read cannot
change its answer. It is also why this day has no proof with Kani. There is no small function to
prove.
