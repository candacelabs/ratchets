# `no-underscore-imports`

Outside paths excluded by @python_tests, report the first identifier in each
plain or aliased import name when it starts with an underscore.

Let $C$ be the modeled query occurrences in a parsed file and $R$ the reported
occurrences. The conjecture specifies occurrence membership.

$$
c \in R \iff c \in C \land \bigl(\neg T(c) \land N(c) \land \operatorname{startsWith}(H(c),\texttt{\_})\bigr).
$$

Here $T$ denotes a path matched by @python_tests, $N$ selects the original name
in an import or from-import statement, and $H$ is the first identifier of that
name. The query reports the identifier itself. Aliases, from-import module
names, and later dotted components do not determine the result.
