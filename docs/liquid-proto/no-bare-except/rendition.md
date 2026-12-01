# no-bare-except

Let $Q(n)$ mean that the query captures the parsed Python node $n$.

$$
\forall n,\qquad Q(n) \iff E(n) \land B(n).
$$

Here $E$ marks an `except_clause` node and $B$ marks the presence of a direct `block` child. A typed handler such as `except ValueError:` can satisfy both conditions because the query only requires the block. A `finally` clause has a different node kind.

The statement concerns capture membership on an already parsed tree. The
executor handles parsing, capture ordering and multiplicity, and diagnostic
locations.

Legacy rule [`no-bare-except.toml`](../../../builtin-ratchets/python/ast/no-bare-except.toml).
