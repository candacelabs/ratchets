# no-make-composite-seed

Report `make_composite_seed(` when its preceding character is matched by the class excluding ASCII letters and underscores.

$$
R(\ell,s) = \begin{cases}
\operatorname{map}(\operatorname{snap}_s, \operatorname{scan}_p(s)) & \ell=\mathrm{python},\\
[] & \text{otherwise}.
\end{cases}
$$

Here $p$ is the exact RE# expression below. The scan runs over source bytes and returns the ordered RE# matches. Its defaults disable multiline and dot-all matching. Inline flags in the expression still apply. An engine error produces an empty sequence. Each reported span is snapped outward to UTF-8 character boundaries. These spans model diagnostic locations before formatting.

```text
[^a-zA-Z_]make_composite_seed\(
```

The preceding character belongs to the match. A dot can satisfy the class, and a spelling at the start of input lacks the required prefix.
