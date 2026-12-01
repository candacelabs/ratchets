# `no-inline-functions`

Outside paths excluded by @python_tests, report a Python function definition
when the closest function-or-class ancestor is a function definition.

Let $C$ be the modeled query occurrences in a parsed file and $R$ the reported
occurrences. The conjecture specifies occurrence membership.

$$
c \in R \iff c \in C \land \bigl(\neg T(c) \land k(c)=\texttt{function\_definition} \land B(c)=\texttt{function\_definition}\bigr).
$$

Here $T$ denotes a path matched by @python_tests, $k$ is the node kind, and $B$
selects the first function or class from the nearest-first ancestor list. Blocks
and decorator wrappers are transparent. The report covers the nested function
definition. A method inside a locally defined class has a class boundary and is
allowed.
