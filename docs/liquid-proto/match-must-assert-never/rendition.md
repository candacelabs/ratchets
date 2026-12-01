# match-must-assert-never

Let $Q(n)$ mean that the query captures the parsed Python node $n$.

$$
\forall n,\qquad Q(n) \iff M(n) \land \neg W(t(n)).
$$

Here $M$ indicates a match statement and $t$ is its full source text. The predicate $W$ holds when the Tree-sitter text predicate finds a substring matching `case\s+_\s+as\s+\w+\s*:\s*\n?\s*assert_never\(\w+\)`. Lean takes this regex recognizer as a parameter. The query can accept a substring anywhere in the captured text, and the two word matches are independent. Capture membership alone gives no guarantee of exhaustiveness.

The statement concerns capture membership on an already parsed tree. The
executor handles parsing, capture ordering and multiplicity, and diagnostic
locations.

Legacy rule [`match-must-assert-never.toml`](../../../builtin-ratchets/python/ast/match-must-assert-never.toml).
