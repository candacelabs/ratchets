# no-args-in-docstrings

Report a triple double quote followed by `Args:` with at most 500 intervening pattern units, including newlines.

$$
R(\ell,s) = \begin{cases}
\operatorname{map}(\operatorname{snap}_s, \operatorname{scan}_p(s)) & \ell=\mathrm{python},\\
[] & \text{otherwise}.
\end{cases}
$$

Here $p$ is the exact RE# expression below. The scan runs over source bytes and returns the ordered RE# matches. Its defaults disable multiline and dot-all matching. Inline flags in the expression still apply. An engine error produces an empty sequence. Each reported span is snapped outward to UTF-8 character boundaries. These spans model diagnostic locations before formatting.

```text
"""[\s\S]{0,500}Args:
```

The span starts at the opening quote sequence and ends just after `Args:`. The pattern can cross a closing quote sequence because it scans source text.
