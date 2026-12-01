# no-relative-imports

A line starting exactly with `from`, followed by one or more whitespace characters and a dot, is eligible in Python source. Leading indentation prevents the line-start match.

Write the UTF-8 source as $s=u\,m\,v$, where juxtaposition concatenates byte
sequences and $m$ is a candidate span. Its condition is

$$
(u=\epsilon\lor \operatorname{last}(u)=\mathrm{LF})\land m\in\texttt{from}\,W^+\,\texttt{.}
$$

$W$ is the RE# whitespace class, which includes line breaks.

For a file selected as Python, the conjecture predicts a
diagnostic on a successful scan exactly when some such span exists. RE# selects
the actual matches and the Rust executor computes their diagnostic locations.
