# no-unnumbered-pyre-fixme

The literal `# pyre-fixme` is eligible unless immediately followed by brackets enclosing a nonempty run of regex digits, commas or whitespace. The legacy exception can accept comma-only or whitespace-only payloads.

Write the UTF-8 source as $s=u\,m\,v$, where juxtaposition concatenates byte
sequences and $m$ is a candidate span. Its condition is

$$
m=\texttt{\# pyre-fixme}\land v\notin\texttt{[}\,C^+\,\texttt{]}\,\Sigma^*
$$

$C$ is the RE# union of digits, commas, and whitespace. $\Sigma$ is the byte alphabet.

For a file selected as Python, the conjecture predicts a
diagnostic on a successful scan exactly when some such span exists. RE# selects
the actual matches and the Rust executor computes their diagnostic locations.
