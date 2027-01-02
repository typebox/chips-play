---
id: DD-audit-compares-the-bytes-of-the-request
title: The Audit Compares the Bytes of the Request
---
A receipt has a list of fingerprints, and chips compares each one. An audit needs no such list: the
request has all the files in it already. chips makes the request again and compares the bytes.

So one rule covers all that the model saw: the requirement, its tests, the code, the lines that ran
and the question. What is not in the request is not in the rule: the steps of a scenario, a helper,
a library or a setting. The model never saw those, and a change there does not make the audit old.
The price is that a small change, such as a new comment, makes an audit old too.

The model can also be a new one. That does not make an audit old. The record says which model it
was.
