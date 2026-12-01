# rust-no-fixme-comments

Report Rust line or block comment nodes whose text contains `FIXME` under the case-insensitive query predicate.

$$
R(\ell,p,n) \iff E(\ell,p) \land \operatorname{comment}(n)\land\operatorname{contains}_{\mathrm{ci}}(n,\texttt{FIXME}).
$$

$R$ denotes a diagnostic at the captured node $n$. The eligibility predicate $E$ requires Rust. The node facts are taken from the tree-sitter parse.

The whole comment is captured. The query requires a comment node and imposes no word boundary around the marker.
