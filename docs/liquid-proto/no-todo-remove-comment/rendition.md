# no-todo-remove-comment

The exact `# TODO remove` text is eligible in Python source only at end of input or immediately before a line feed. Text or spaces after `remove` block this match.

Write the UTF-8 source as $s=u\,m\,v$, where juxtaposition concatenates byte
sequences and $m$ is a candidate span. Its condition is

$$
m=\texttt{\# TODO remove}\land(v=\epsilon\lor\operatorname{first}(v)=\mathrm{LF})
$$

For a file selected as Python, the conjecture predicts a
diagnostic on a successful scan exactly when some such span exists. RE# selects
the actual matches and the Rust executor computes their diagnostic locations.
