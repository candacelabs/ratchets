# no-bare-print

Let $Q(n)$ mean that the query captures the parsed Python node $n$.

$$
\forall n,\qquad Q(n) \iff E(n) \land \texttt{print}\in I(n).
$$

Here $E$ identifies an expression statement and $I$ lists the bare function identifiers of its direct call children. An assignment places the call deeper in the tree. An attribute call such as `logger.info(value)` supplies no bare function identifier.

The statement concerns capture membership on an already parsed tree. The
executor handles parsing, capture ordering and multiplicity, and diagnostic
locations.

Legacy rule [`no-bare-print.toml`](../../../builtin-ratchets/python/ast/no-bare-print.toml).
