# no-ssh-subprocess

The exact `subprocess.` prefix, one of five method names and an immediate opening parenthesis start an eligible span in Python source when `ssh` appears before the next closing parenthesis. The test treats `ssh` as a substring and can span newlines.

Write the UTF-8 source as $s=u\,m\,v$, where juxtaposition concatenates byte
sequences and $m$ is a candidate span. Its condition is

$$
m\in\texttt{subprocess.}\,M\,\texttt{(}\,P^*\,\texttt{ssh}\,P^*\,\texttt{)}
$$

$M$ contains the five method names `Popen`, `run`, `call`, `check_call`, and `check_output`. $P$ contains every byte except `)`.

For a file selected as Python, the conjecture predicts a
diagnostic on a successful scan exactly when some such span exists. RE# selects
the actual matches and the Rust executor computes their diagnostic locations.
