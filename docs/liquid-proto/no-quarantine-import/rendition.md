# no-quarantine-import

Optional whitespace, `from` or `import`, mandatory whitespace, and then text reaching the substring `quarantine` form an eligible span in Python source. The wildcard after mandatory whitespace cannot cross LF. The whitespace can cross LF.

Write the UTF-8 source as $s=u\,m\,v$, where juxtaposition concatenates byte
sequences and $m$ is a candidate span. Its condition is

$$
m\in W^*\,\{\texttt{from},\texttt{import}\}\,W^+\,N^*\,\texttt{quarantine}
$$

$W$ is the RE# whitespace class and $N$ contains every byte except LF.

For a file selected as Python, the conjecture predicts a
diagnostic on a successful scan exactly when some such span exists. RE# selects
the actual matches and the Rust executor computes their diagnostic locations.
