# `no-any`

Report each TypeScript type_identifier node regardless of its spelling.

Let $C$ be the modeled query occurrences in a parsed file and $R$ the reported
occurrences. The conjecture specifies occurrence membership.

$$
c \in R \iff c \in C \land \bigl(k(c)=\texttt{type\_identifier}\bigr).
$$

Here $k$ is the parsed node kind. The report covers the whole type identifier.
The legacy query writes its equality predicate as a separate top-level pattern,
so it does not constrain the capture pattern. Primitive annotations such as any
and string have kind predefined_type. Alias names and references such as Value
have kind type_identifier and are reported.
