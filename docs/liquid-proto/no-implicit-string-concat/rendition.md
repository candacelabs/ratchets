# no-implicit-string-concat

Report a multiline-anchored text prefix with a nonempty double-quoted segment followed by whitespace, an optional lowercase `f`, and a second double quote with nonempty content.

$$
R(\ell,s) = \begin{cases}
\operatorname{map}(\operatorname{snap}_s, \operatorname{scan}_p(s)) & \ell=\mathrm{python},\\
[] & \text{otherwise}.
\end{cases}
$$

Here $p$ is the exact RE# expression below. The scan runs over source bytes and returns the ordered RE# matches. Its defaults disable multiline and dot-all matching. Inline flags in the expression still apply. An engine error produces an empty sequence. Each reported span is snapped outward to UTF-8 character boundaries. These spans model diagnostic locations before formatting.

```text
(?m)^[^"\n]*"[^"]+"\s*f?"[^"]+
```

The whitespace may be empty or span lines. The pattern begins at a line start, and its second segment does not require a closing quote.
