# no-unnumbered-pyre-ignore

The literal `# pyre-ignore` is eligible unless immediately followed by `-all-errors` or by brackets containing a nonempty run of regex digits, commas or whitespace. The `-all-errors` exception is a prefix test.

Write the UTF-8 source as $s=u\,m\,v$, where juxtaposition concatenates byte
sequences and $m$ is a candidate span. Its condition is

$$
m=\texttt{\# pyre-ignore}\land v\notin(\texttt{-all-errors}\ \cup\ \texttt{[}\,C^+\,\texttt{]})\,\Sigma^*
$$

$C$ is the RE# union of digits, commas, and whitespace. $\Sigma$ is the byte alphabet.

For a file selected as Python, the conjecture predicts a
diagnostic on a successful scan exactly when some such span exists. RE# selects
the actual matches and the Rust executor computes their diagnostic locations.
