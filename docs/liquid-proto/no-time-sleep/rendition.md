# no-time-sleep

Python source is eligible at a word-bounded `time.sleep` prefix followed by optional whitespace and `(`, or at `from time import sleep` with flexible whitespace and outer word boundaries.

Write the UTF-8 source as $s=u\,m\,v$, where juxtaposition concatenates byte
sequences and $m$ is a candidate span. Its condition is

$$
B_\ell(u)\land\bigl(m\in\texttt{time.sleep}\,W^*\,\texttt{(}\ \lor\ (B_r(v)\land m\in\texttt{from}\,W^+\,\texttt{time}\,W^+\,\texttt{import}\,W^+\,\texttt{sleep})\bigr)
$$

$W$ is the RE# whitespace class. $B_\ell$ and $B_r$ mark word boundaries.

For a file selected as Python, the conjecture predicts a
diagnostic on a successful scan exactly when some such span exists. RE# selects
the actual matches and the Rust executor computes their diagnostic locations.
