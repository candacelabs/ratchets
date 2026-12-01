# no-bare-exit

Let $Q(n)$ mean that the query captures the parsed Python node $n$.

$$
\forall n,\qquad Q(n) \iff K(n) \land f(n)=\texttt{exit} \land I(n).
$$

Here $K$ marks a call, $f$ is its function identifier when bare, and $I$ marks a direct integer child of its argument list. The query accepts an integer among multiple arguments. A negative literal has a unary expression around its integer, and `sys.exit` is an attribute.

The statement concerns capture membership on an already parsed tree. The
executor handles parsing, capture ordering and multiplicity, and diagnostic
locations.

Legacy rule [`no-bare-exit.toml`](../../../builtin-ratchets/python/ast/no-bare-exit.toml).
