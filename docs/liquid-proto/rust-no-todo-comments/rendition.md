# rust-no-todo-comments

Report Rust line or block comment nodes whose text contains `TODO` under the case-insensitive query predicate.

$$
R(\ell,p,n) \iff E(\ell,p) \land \operatorname{comment}(n)\land\operatorname{contains}_{\mathrm{ci}}(n,\texttt{TODO}).
$$

$R$ denotes a diagnostic at the captured node $n$. The eligibility predicate $E$ requires Rust. The node facts are taken from the tree-sitter parse.

The whole comment is captured. A `todo!` macro invocation is outside the comment query, and the marker inside a comment needs no word boundary.
