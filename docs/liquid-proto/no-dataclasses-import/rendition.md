# no-dataclasses-import

Report `import` or `from` followed by whitespace and the standalone word `dataclasses`.

$$
R(\ell,s) = \begin{cases}
\operatorname{map}(\operatorname{snap}_s, \operatorname{scan}_p(s)) & \ell=\mathrm{python},\\
[] & \text{otherwise}.
\end{cases}
$$

Here $p$ is the exact RE# expression below. The scan runs over source bytes and returns the ordered RE# matches. Its defaults disable multiline and dot-all matching. Inline flags in the expression still apply. An engine error produces an empty sequence. Each reported span is snapped outward to UTF-8 character boundaries. These spans model diagnostic locations before formatting.

```text
\bimport\s+dataclasses\b|\bfrom\s+dataclasses\b
```

Word boundaries exclude `dataclasses_json` and permit a dot after `dataclasses`.
