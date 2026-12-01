# no-pyre-fixme

The literal `# pyre-fixme` is eligible anywhere in Python source, including numbered suppressions.

Write the UTF-8 source as $s=u\,m\,v$, where juxtaposition concatenates byte
sequences and $m$ is a candidate span. Its condition is

$$
m=\texttt{\# pyre-fixme}
$$

For a file selected as Python, the conjecture predicts a
diagnostic on a successful scan exactly when some such span exists. RE# selects
the actual matches and the Rust executor computes their diagnostic locations.
