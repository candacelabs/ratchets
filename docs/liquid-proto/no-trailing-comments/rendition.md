# no-trailing-comments

An eligible span in Python source starts with a character outside the whitespace class and distinct from `#`, continues without LF, and ends in space or tab followed by `#`. A standalone comment with a second hash after ordinary text can also satisfy the pattern.

Write the UTF-8 source as $s=u\,m\,v$, where juxtaposition concatenates byte
sequences and $m$ is a candidate span. Its condition is

$$
m\in F\,N^*\,\{\mathrm{SP},\mathrm{TAB}\}\,\texttt{\#}
$$

$F$ is the RE# class `[^\s#]` and $N$ contains every byte except LF.

For a file selected as Python, the conjecture predicts a
diagnostic on a successful scan exactly when some such span exists. RE# selects
the actual matches and the Rust executor computes their diagnostic locations.
