# Python global declarations

Let $N$ be the list of nodes in an already parsed Python syntax tree, $k(n)$
be the kind of node $n$, and $C(N)$ be the subsequence selected by the query.

$$
\forall N,\ n,\qquad
n \in C(N) \iff n \in N \land k(n)=\texttt{global\_statement}.
$$

A declaration such as “global state” inside a function is captured. The same
text in a string or comment is outside the capture. A statement declaring
several names remains one node and produces one capture.

The conjecture covers capture membership given parser-produced node kinds.
The existing Tree-sitter executor handles parsing, parser recovery, diagnostic
order and multiplicity, and the conversion of node spans to reported locations.
