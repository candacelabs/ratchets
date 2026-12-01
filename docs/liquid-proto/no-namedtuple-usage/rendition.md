# no-namedtuple-usage

Report the standalone word `namedtuple` followed by optional whitespace and an opening parenthesis.

$$
R(\ell,s) = \begin{cases}
\operatorname{map}(\operatorname{snap}_s, \operatorname{scan}_p(s)) & \ell=\mathrm{python},\\
[] & \text{otherwise}.
\end{cases}
$$

Here $p$ is the exact RE# expression below. The scan runs over source bytes and returns the ordered RE# matches. Its defaults disable multiline and dot-all matching. Inline flags in the expression still apply. An engine error produces an empty sequence. Each reported span is snapped outward to UTF-8 character boundaries. These spans model diagnostic locations before formatting.

```text
\bnamedtuple\s*\(
```

A preceding dot satisfies the leading word boundary. A bare import or reference without a following parenthesis does not match.
