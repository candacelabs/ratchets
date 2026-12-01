# no-init-docstrings

Report text beginning with `def __init__` and running up to its first colon, then whitespace and a triple double quote.

$$
R(\ell,s) = \begin{cases}
\operatorname{map}(\operatorname{snap}_s, \operatorname{scan}_p(s)) & \ell=\mathrm{python},\\
[] & \text{otherwise}.
\end{cases}
$$

Here $p$ is the exact RE# expression below. The scan runs over source bytes and returns the ordered RE# matches. Its defaults disable multiline and dot-all matching. Inline flags in the expression still apply. An engine error produces an empty sequence. Each reported span is snapped outward to UTF-8 character boundaries. These spans model diagnostic locations before formatting.

```text
(?m)def __init__[^:]*:\s+"""
```

A colon in a parameter annotation can prevent a match. The pattern does not require a parsed method or a closing docstring delimiter.
