# `no-untyped-args-kwargs`

Report each *args or **kwargs occurrence in a parameters node when its
annotation is absent or differs textually from P.args or P.kwargs respectively.

Let $C$ be the modeled query occurrences in a parsed file and $R$ the reported
occurrences. The conjecture specifies occurrence membership.

$$
c \in R \iff c \in C \land \bigl(P(c) \land \bigl((L(c)\land n(c)=\texttt{args}\land a(c)\ne\texttt{P.args})\lor(D(c)\land n(c)=\texttt{kwargs}\land a(c)\ne\texttt{P.kwargs})\bigr)\bigr).
$$

Here $P$ selects a parameter occurrence, $L$ and $D$ identify the list and
dictionary splat kinds, $n$ is the name, and $a$ is the optional raw annotation
text. Missing text differs from either required spelling. Each violating
parameter is reported separately, with its annotation included if present.
