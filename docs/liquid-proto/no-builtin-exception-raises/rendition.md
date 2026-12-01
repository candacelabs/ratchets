# no-builtin-exception-raises

Report `raise` followed by whitespace, a listed exception name, and an immediate opening parenthesis.

$$
R(\ell,s) = \begin{cases}
\operatorname{map}(\operatorname{snap}_s, \operatorname{scan}_p(s)) & \ell=\mathrm{python},\\
[] & \text{otherwise}.
\end{cases}
$$

Here $p$ is the exact RE# expression below. The scan runs over source bytes and returns the ordered RE# matches. Its defaults disable multiline and dot-all matching. Inline flags in the expression still apply. An engine error produces an empty sequence. Each reported span is snapped outward to UTF-8 character boundaries. These spans model diagnostic locations before formatting.

```text
raise\s+(ValueError|KeyError|TypeError|AttributeError|IndexError|RuntimeError|OSError|IOError)\(
```

The names are `ValueError`, `KeyError`, `TypeError`, `AttributeError`, `IndexError`, `RuntimeError`, `OSError`, and `IOError`. A qualified name or an intervening space before `(` falls outside the pattern.
