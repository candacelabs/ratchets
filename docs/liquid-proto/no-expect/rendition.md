# no-expect

Report a Rust call expression whose function is a field expression with the field identifier `expect`.

$$
R(\ell,p,n) \iff E(\ell,p) \land \operatorname{callField}(n,\texttt{expect}).
$$

$R$ denotes a diagnostic at the captured node $n$. The eligibility predicate $E$ requires Rust and a path matching neither excluded glob. The node facts are taken from the tree-sitter parse.

The whole call is captured. Free calls and other method names are outside the query. The built-in excludes paths matching `**/tests/**` or `**/benches/**`.
