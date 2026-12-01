# classmethod-builder-naming

Let $Q(n)$ mean that the query captures the parsed Python node $n$.

$$
\forall n,\qquad Q(n) \iff D(n) \land \texttt{classmethod}\in I(n) \land \forall p\in P,\ \neg\operatorname{startsWith}(f(n),p).
$$

Here $D$ identifies a decorated function definition, $I$ lists its direct decorator identifiers, and $f$ is its name. The prefixes $P$ are `from_`, `build`, `_build`, `load`, `get_config`, and `__get_pydantic_core_schema__`. Any suffix after an allowed prefix is accepted. A qualified or called decorator has a different syntax shape.

The statement concerns capture membership on an already parsed tree. The
executor handles parsing, capture ordering and multiplicity, and diagnostic
locations.

Legacy rule [`classmethod-builder-naming.toml`](../../../builtin-ratchets/python/ast/classmethod-builder-naming.toml).
