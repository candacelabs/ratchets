# `python-no-todo-comments`

Report Python comment nodes whose text contains a substring matched by the
case-insensitive TODO regex.

Let $C$ be the modeled query occurrences in a parsed file and $R$ the reported
occurrences. The conjecture specifies occurrence membership.

$$
c \in R \iff c \in C \land \bigl(k(c)=\texttt{comment} \land T(c)\bigr).
$$

Here $k$ is the syntax node kind and $T$ is the unanchored regex predicate
`(?i)TODO` on its text. The report covers the whole comment. String literals
supply no comment node and the match does not require word boundaries.
