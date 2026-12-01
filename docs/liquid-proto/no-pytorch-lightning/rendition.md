# no-pytorch-lightning

Python source is eligible at either literal `import pytorch_lightning` or `from pytorch_lightning`. Each spelling uses one space and can match the prefix of a longer package name.

Write the UTF-8 source as $s=u\,m\,v$, where juxtaposition concatenates byte
sequences and $m$ is a candidate span. Its condition is

$$
m\in\{\texttt{import pytorch\_lightning},\texttt{from pytorch\_lightning}\}
$$

For a file selected as Python, the conjecture predicts a
diagnostic on a successful scan exactly when some such span exists. RE# selects
the actual matches and the Rust executor computes their diagnostic locations.
