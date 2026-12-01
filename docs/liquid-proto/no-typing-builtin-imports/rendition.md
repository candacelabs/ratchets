# `no-typing-builtin-imports`

Report the first identifier of each plain or aliased from-import name whose
module is exactly typing and whose first identifier is Dict, List, Set, Tuple,
or Optional.

Let $C$ be the modeled query occurrences in a parsed file and $R$ the reported
occurrences. The conjecture specifies occurrence membership.

$$
c \in R \iff c \in C \land \bigl(F(c) \land M(c)=\texttt{typing} \land H(c)\in\{\texttt{Dict},\texttt{List},\texttt{Set},\texttt{Tuple},\texttt{Optional}\}\bigr).
$$

Here $F$ selects a from-import occurrence, $M$ is its dotted module text, and
$H$ is the first identifier in the imported dotted name before aliasing. The
report site is that identifier. A renamed forbidden import is still reported,
whereas a permitted import renamed to a forbidden spelling is allowed.
