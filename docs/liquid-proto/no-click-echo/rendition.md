# no-click-echo

Report the boundary-delimited `click.echo` spelling or a `from click import` sequence whose import tail reaches `echo` before a non-word character or end of input.

$$
R(\ell,s) = \begin{cases}
\operatorname{map}(\operatorname{snap}_s, \operatorname{scan}_p(s)) & \ell=\mathrm{python},\\
[] & \text{otherwise}.
\end{cases}
$$

Here $p$ is the exact RE# expression below. The scan runs over source bytes and returns the ordered RE# matches. Its defaults disable multiline and dot-all matching. Inline flags in the expression still apply. An engine error produces an empty sequence. Each reported span is snapped outward to UTF-8 character boundaries. These spans model diagnostic locations before formatting.

```text
\bclick\.echo\b|\bfrom\s+click\s+import\s+.*echo(?=\W|\z)
```

The import branch allows text before `echo` on the import tail, and its lookahead leaves the following delimiter out of the match.
