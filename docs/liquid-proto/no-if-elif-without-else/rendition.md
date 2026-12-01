# `no-if-elif-without-else`

Report the Python if statement for each elif clause in its alternative field
when a consequence is present.

Let $C$ be the modeled query occurrences in a parsed file and $R$ the reported
occurrences. The conjecture specifies occurrence membership.

$$
c \in R \iff c \in C \land \bigl(\operatorname{consequence}(c) \land \operatorname{alternativeKind}(c)=\texttt{elif\_clause}\bigr).
$$

Each candidate pairs an if statement with one alternative child. The report site
is the whole if statement. A final else clause does not suppress captures for
preceding elif clauses. A plain if or an if with only an else supplies no
qualifying alternative.
