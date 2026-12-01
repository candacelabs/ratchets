# no-numpy-default-rng

Report `np.random.default_rng(` or `numpy.random.default_rng(` in Python source.

$$
R(\ell,s) = \begin{cases}
\operatorname{map}(\operatorname{snap}_s, \operatorname{scan}_p(s)) & \ell=\mathrm{python},\\
[] & \text{otherwise}.
\end{cases}
$$

Here $p$ is the exact RE# expression below. The scan runs over source bytes and returns the ordered RE# matches. Its defaults disable multiline and dot-all matching. Inline flags in the expression still apply. An engine error produces an empty sequence. Each reported span is snapped outward to UTF-8 character boundaries. These spans model diagnostic locations before formatting.

```text
(np|numpy)\.random\.default_rng\(
```

The checker uses these literal qualifiers and immediate punctuation. It does not resolve aliases and has no leading boundary.
