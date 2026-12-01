# no-pydantic-model-copy-update

The source must contain `.model_copy(` followed on the same line by bytes ending in `update)`. The usual `update=values` spelling alone does not satisfy the legacy pattern.

Write the UTF-8 source as $s=u\,m\,v$, where juxtaposition concatenates byte
sequences and $m$ is a candidate span. Its condition is

$$
m\in\texttt{.model\_copy(}\,N^*\,\texttt{update)}
$$

$N$ contains every byte except LF.

For a file selected as Python, the conjecture predicts a
diagnostic on a successful scan exactly when some such span exists. RE# selects
the actual matches and the Rust executor computes their diagnostic locations.
