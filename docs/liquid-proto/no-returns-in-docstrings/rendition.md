# no-returns-in-docstrings

A double-triple-quote marker followed after at most 500 intervening bytes by the case-sensitive `Returns:` text is eligible in Python source. Intervening newlines and closing quotes are permitted.

Write the UTF-8 source as $s=u\,m\,v$, where juxtaposition concatenates byte
sequences and $m$ is a candidate span. Its condition is

$$
m=\texttt{"""}\,b\,\texttt{Returns:}\land |b|\le 500
$$

For a file selected as Python, the conjecture predicts a
diagnostic on a successful scan exactly when some such span exists. RE# selects
the actual matches and the Rust executor computes their diagnostic locations.
