# no-exec-usage

Let $Q(n)$ mean that the query captures the parsed Python node $n$.

$$
\forall n,\qquad Q(n) \iff K(n) \land f(n)=\texttt{exec}.
$$

Here $K$ marks a call and $f$ is the text of its function node when that node is an identifier. Arguments and name bindings are outside the test. Attribute calls and references without a call have a different syntax shape.

The statement concerns capture membership on an already parsed tree. The
executor handles parsing, capture ordering and multiplicity, and diagnostic
locations.

Legacy rule [`no-exec-usage.toml`](../../../builtin-ratchets/python/ast/no-exec-usage.toml).
