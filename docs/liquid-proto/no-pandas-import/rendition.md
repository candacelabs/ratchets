# no-pandas-import

An `import` or `from` token followed by whitespace and the complete word `pandas` is eligible in Python source. The boundary admits a dotted submodule and excludes `pandas_tools`.

Write the UTF-8 source as $s=u\,m\,v$, where juxtaposition concatenates byte
sequences and $m$ is a candidate span. Its condition is

$$
B_\ell(u)\land B_r(v)\land m\in\{\texttt{import},\texttt{from}\}\,W^+\,\texttt{pandas}
$$

$W$ is the RE# whitespace class. $B_\ell$ and $B_r$ mark word boundaries.

For a file selected as Python, the conjecture predicts a
diagnostic on a successful scan exactly when some such span exists. RE# selects
the actual matches and the Rust executor computes their diagnostic locations.
