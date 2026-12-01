# no-inline-imports

Report lines with leading spaces or tabs followed by `import` and a word, or by `from`, a non-whitespace module spelling, and the standalone `import` keyword.

$$
R(\ell,s) = \begin{cases}
\operatorname{map}(\operatorname{snap}_s, \operatorname{scan}_p(s)) & \ell=\mathrm{python},\\
[] & \text{otherwise}.
\end{cases}
$$

Here $p$ is the exact RE# expression below. The scan runs over source bytes and returns the ordered RE# matches. Its defaults disable multiline and dot-all matching. Inline flags in the expression still apply. An engine error produces an empty sequence. Each reported span is snapped outward to UTF-8 character boundaries. These spans model diagnostic locations before formatting.

```text
(?m)^[ \t]+import\s+\w+|^[ \t]+from\s+\S+\s+import\b
```

The multiline anchors test indentation. A class or conditional body is in scope as well as a function body.
