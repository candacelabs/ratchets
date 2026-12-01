# `no-init-in-non-exception-classes`

Outside paths excluded by @python_tests, report a class for each direct function
definition in its body named __init__ when the class name lacks the Exception
and Error suffixes.

Let $C$ be the modeled query occurrences in a parsed file and $R$ the reported
occurrences. The conjecture specifies occurrence membership.

$$
c \in R \iff c \in C \land \bigl(\neg T(c) \land D(c) \land m(c)=\texttt{\_\_init\_\_} \land \neg E(c)\bigr).
$$

Here $T$ denotes a path matched by @python_tests, $D$ a direct function child of
the class body, $m$ its name, and $E$ a class name ending in Exception or Error.
The report covers the class. Inheritance is irrelevant to this suffix test. A
decorator inserts an intervening syntax node and removes the direct-child match.
