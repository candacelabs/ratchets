# no-unwrap

Report a Rust call expression whose function is a field expression with the field identifier `unwrap`.

$$
R(\ell,p,n) \iff E(\ell,p) \land \operatorname{callField}(n,\texttt{unwrap}).
$$

$R$ denotes a diagnostic at the captured node $n$. The eligibility predicate $E$ requires Rust and a path matching neither excluded glob. The node facts are taken from the tree-sitter parse.

The whole call is captured. Exact field spelling excludes `unwrap_or_default`. The built-in excludes paths matching `**/tests/**` or `**/benches/**`.
