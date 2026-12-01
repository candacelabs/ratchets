# `no-while-true`

Report Python while statements whose direct condition node is the true literal.

Let $C$ be the modeled query occurrences in a parsed file and $R$ the reported
occurrences. The conjecture specifies occurrence membership.

$$
c \in R \iff c \in C \land \bigl(k(c)=\texttt{while\_statement} \land \operatorname{conditionKind}(c)=\texttt{true}\bigr).
$$

Here $k$ is the syntax node kind. The report covers the whole while statement,
even if its body terminates immediately. Parenthesized True and truthy
expressions have different direct condition node kinds.
