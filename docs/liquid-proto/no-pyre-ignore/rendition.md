# no-pyre-ignore

The literal `# pyre-ignore` is eligible anywhere in Python source, including the `-all-errors` and numbered forms.

Write the UTF-8 source as $s=u\,m\,v$, where juxtaposition concatenates byte
sequences and $m$ is a candidate span. Its condition is

$$
m=\texttt{\# pyre-ignore}
$$

For a file selected as Python, the conjecture predicts a
diagnostic on a successful scan exactly when some such span exists. RE# selects
the actual matches and the Rust executor computes their diagnostic locations.
