# attrs-decorator

Let $Q(n)$ mean that the query captures the parsed Python node $n$.

$$
\forall n,\qquad Q(n) \iff D(n) \land o(n)=\texttt{attr} \land m(n)=\texttt{s} \land a(n)\notin A.
$$

Here $D$ indicates a call decorator on an attribute of a bare identifier. Its receiver and member texts are $o$ and $m$, and $a$ includes the argument list’s parentheses. The set $A$ contains exactly the strings with mandatory `auto_attribs=True`, optional preceding `auto_exc=True` and optional following `frozen=True`, `kw_only=True`, and `repr=False` in that order. Delimit adjacent flags with a comma and one space. Different spacing or a trailing comma changes the matched text.

The statement concerns capture membership on an already parsed tree. The
executor handles parsing, capture ordering and multiplicity, and diagnostic
locations.

Legacy rule [`attrs-decorator.toml`](../../../builtin-ratchets/python/ast/attrs-decorator.toml).
