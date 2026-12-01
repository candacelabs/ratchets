# no-num-prefix

Report a word-boundary occurrence of `num_` followed by at least one word character, `numOf`, or the RE# branch written as `num[A-Z]`. The production scanner also reports `number`.

$$
R(\ell,s) = \begin{cases}
\operatorname{map}(\operatorname{snap}_s, \operatorname{scan}_p(s)) & \ell=\mathrm{python},\\
[] & \text{otherwise}.
\end{cases}
$$

Here $p$ is the exact RE# expression below. The scan runs over source bytes and returns the ordered RE# matches. Its defaults disable multiline and dot-all matching. Inline flags in the expression still apply. An engine error produces an empty sequence. Each reported span is snapped outward to UTF-8 character boundaries. These spans model diagnostic locations before formatting.

```text
\bnum_\w+|\bnumOf|\bnum[A-Z]
```

The latter two branches have no explicit trailing boundary. The current RE# executor reports whole words for the positive probes and also reports `number` in `number = 2`. The formula uses the actual engine selection and byte spans. The raw-source check also covers comments and strings.
