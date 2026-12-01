# no-byte-index-source

Report bracketed source text containing `.start_byte`, a colon, and an `.end_byte` immediately before the closing bracket.

$$
R(\ell,s) = \begin{cases}
\operatorname{map}(\operatorname{snap}_s, \operatorname{scan}_p(s)) & \ell=\mathrm{python},\\
[] & \text{otherwise}.
\end{cases}
$$

Here $p$ is the exact RE# expression below. The scan runs over source bytes and returns the ordered RE# matches. Its defaults disable multiline and dot-all matching. Inline flags in the expression still apply. An engine error produces an empty sequence. Each reported span is snapped outward to UTF-8 character boundaries. These spans model diagnostic locations before formatting.

```text
\[.*\.start_byte\s*:.*\.end_byte\]
```

The dot repetitions use default dot matching, which excludes newlines, for their intervening text, with whitespace explicitly allowed just before the colon. The rule does not resolve the sliced value or node identity.
