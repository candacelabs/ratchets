# no-fstring-logging

Report `logger.` followed by a listed method and the immediate prefix `(f`.

$$
R(\ell,s) = \begin{cases}
\operatorname{map}(\operatorname{snap}_s, \operatorname{scan}_p(s)) & \ell=\mathrm{python},\\
[] & \text{otherwise}.
\end{cases}
$$

Here $p$ is the exact RE# expression below. The scan runs over source bytes and returns the ordered RE# matches. Its defaults disable multiline and dot-all matching. Inline flags in the expression still apply. An engine error produces an empty sequence. Each reported span is snapped outward to UTF-8 character boundaries. These spans model diagnostic locations before formatting.

```text
logger\.(trace|debug|info|warning|error|exception)\(f
```

The methods are `trace`, `debug`, `info`, `warning`, `error`, and `exception`. The match ends at `f`, so the checker does not require a quote after it.
