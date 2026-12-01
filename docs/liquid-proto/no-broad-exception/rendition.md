# no-broad-exception

Let $Q(n)$ mean that the query captures the parsed Python node $n$.

$$
\forall n,\qquad Q(n) \iff E(n) \land (\texttt{Exception}\in I(n) \lor \texttt{Exception}\in A(n)).
$$

Here $E$ identifies an `except_clause`, $I$ lists its direct identifier children, and $A$ lists direct identifier children of its direct `as_pattern` children. The comparison is exact. Qualified names and tuple members are nested under other nodes. The query uses syntax and leaves name resolution outside the model.

The statement concerns capture membership on an already parsed tree. The
executor handles parsing, capture ordering and multiplicity, and diagnostic
locations.

Legacy rule [`no-broad-exception.toml`](../../../builtin-ratchets/python/ast/no-broad-exception.toml).
