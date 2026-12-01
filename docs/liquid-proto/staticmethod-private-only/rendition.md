# `staticmethod-private-only`

Report a decorated Python function definition for each bare staticmethod
decorator when the function name lacks a leading underscore.

Let $C$ be the modeled query occurrences in a parsed file and $R$ the reported
occurrences. The conjecture specifies occurrence membership.

$$
c \in R \iff c \in C \land \bigl(F(c) \land d(c)=\texttt{staticmethod} \land \neg\operatorname{startsWith}(n(c),\texttt{\_})\bigr).
$$

Here $F$ selects decorated function definitions, $d$ is a decorator text only
when its node is a bare identifier, and $n$ is the function name. The report
covers the decorated definition. Class membership is not required by the
matcher, and qualified or called decorators have a different shape.
