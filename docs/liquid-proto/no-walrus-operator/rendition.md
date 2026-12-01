# no-walrus-operator

The literal ` := ` with one ASCII space on each side is eligible anywhere in Python source. Python accepts the compact spelling, which the pattern skips.

Write the UTF-8 source as $s=u\,m\,v$, where juxtaposition concatenates byte
sequences and $m$ is a candidate span. Its condition is

$$
m=\mathrm{SP}\,\texttt{:=}\,\mathrm{SP}
$$

For a file selected as Python, the conjecture predicts a
diagnostic on a successful scan exactly when some such span exists. RE# selects
the actual matches and the Rust executor computes their diagnostic locations.
