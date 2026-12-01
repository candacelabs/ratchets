# `no-mutable-attr-in-frozen-dataclass`

Report direct annotated class-body assignments with an identifier target and a
type starting with the whole word Dict, List, or Set when an attr.s decorator
has both required raw argument substrings.

Let $C$ be the modeled query occurrences in a parsed file and $R$ the reported
occurrences. The conjecture specifies occurrence membership.

$$
c \in R \iff c \in C \land \bigl(A(c) \land D(c) \land I(c) \land W(c)\in\{\texttt{Dict},\texttt{List},\texttt{Set}\}\bigr).
$$

Here $A$ means an attr.s call decorator with the literal substrings
auto_attribs=True and frozen=True in the argument text. $D$ and $I$ require a
direct class-body assignment expression with an identifier target. $W$ is the
leading annotation word measured using the query regex word boundary. The report
covers the assignment. The matcher works on spelling, so spacing in decorator
arguments and qualified annotations can affect the result.
