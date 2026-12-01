# Unlabeled Python type ignores

Let $s$ be the source text, $m$ the literal marker `# type: ignore`, and
$R(s)$ the modeled offsets reported by the checker. At each position $i$,

$$
i \in R(s) \iff s[i:i+|m|]=m \land s[i+|m|:i+|m|+1]\ne\texttt{[}.
$$

An end-of-input marker matches because the following slice is empty. The
opening bracket alone is enough to suppress a match. The pattern scans raw
source text, so the marker may occur inside a string. The Lean model uses
character offsets for membership. The Rust executor handles byte offsets,
line and column positions, and diagnostic snippets.
