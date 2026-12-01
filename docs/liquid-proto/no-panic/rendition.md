# no-panic

Report a Rust macro invocation whose macro child is a bare identifier with text `panic`.

$$
R(\ell,p,n) \iff E(\ell,p) \land \operatorname{bareMacro}(n,\texttt{panic}).
$$

$R$ denotes a diagnostic at the captured node $n$. The eligibility predicate $E$ requires Rust and a path matching neither excluded glob. The node facts are taken from the tree-sitter parse.

The whole macro invocation is captured. Qualified macro paths use a different node shape. The built-in excludes paths matching `**/tests/**` or `**/benches/**`.
