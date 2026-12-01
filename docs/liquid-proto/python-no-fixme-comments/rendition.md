# python-no-fixme-comments

Let $Q(n)$ mean that the query captures the parsed Python node $n$.

$$
\forall n,\qquad Q(n) \iff C(n) \land F(t(n)).
$$

Here $C$ identifies a Python comment node and $t$ is its text. The predicate $F$ is the search for `(?i)FIXME` using Tree-sitter’s regex semantics, passed as a parameter in Lean. There are no word boundaries, so the marker can occur inside a longer word. The same text inside a string belongs to a different node kind.

The statement concerns capture membership on an already parsed tree. The
executor handles parsing, capture ordering and multiplicity, and diagnostic
locations.

Legacy rule [`no-fixme-comments.toml`](../../../builtin-ratchets/python/ast/no-fixme-comments.toml).
