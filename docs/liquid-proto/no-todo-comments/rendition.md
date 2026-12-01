# no-todo-comments

A case-insensitive TODO token bounded on both sides by word boundaries is eligible in any recognized source language. The token can appear in a comment, string or other source text.

Write the UTF-8 source as $s=u\,m\,v$, where juxtaposition concatenates byte
sequences and $m$ is a candidate span. Its condition is

$$
B_\ell(u)\land \operatorname{fold}(m)=\texttt{todo}\land B_r(v)
$$

$B_\ell$ and $B_r$ mark word boundaries. The fold maps uppercase ASCII letters in the marker to lowercase.

For a file in any recognized source language, the conjecture predicts a
diagnostic on a successful scan exactly when some such span exists. RE# selects
the actual matches and the Rust executor computes their diagnostic locations.
