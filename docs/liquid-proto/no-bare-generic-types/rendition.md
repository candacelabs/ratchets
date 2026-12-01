# no-bare-generic-types

Report a colon followed by a listed bare generic name and then a comma, closing parenthesis, closing bracket, or the end anchor, allowing whitespace around the name.

$$
R(\ell,s) = \begin{cases}
\operatorname{map}(\operatorname{snap}_s, \operatorname{scan}_p(s)) & \ell=\mathrm{python},\\
[] & \text{otherwise}.
\end{cases}
$$

Here $p$ is the exact RE# expression below. The scan runs over source bytes and returns the ordered RE# matches. Its defaults disable multiline and dot-all matching. Inline flags in the expression still apply. An engine error produces an empty sequence. Each reported span is snapped outward to UTF-8 character boundaries. These spans model diagnostic locations before formatting.

```text
:\s*(list|dict|tuple|set|List|Dict|Tuple|Set|Mapping|Sequence)\s*($|[,\)\]])
```

The names are `list`, `dict`, `tuple`, `set`, `List`, `Dict`, `Tuple`, `Set`, `Mapping`, and `Sequence`. An opening type-argument bracket after the name prevents the match.
