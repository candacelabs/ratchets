# `no-typing-cast`

Report Python calls whose callee is the bare identifier cast or the attribute
cast on the identifier typing.

Let $C$ be the modeled query occurrences in a parsed file and $R$ the reported
occurrences. The conjecture specifies occurrence membership.

$$
c \in R \iff c \in C \land \bigl(C(c) \land n(c)=\texttt{cast} \land \bigl(I(c)\lor (A(c)\land o(c)=\texttt{typing})\bigr)\bigr).
$$

Here $C$ selects calls, $n$ is the identifier or attribute name, $I$ denotes an
identifier callee, $A$ denotes an attribute callee, and $o$ is the direct
identifier receiver if present. The report covers the whole call. The query uses
syntax and never resolves bindings or aliases.
