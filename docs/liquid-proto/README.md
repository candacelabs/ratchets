# Liquid Proto ratchet definitions

The version 1 definition is a TOML sidecar for one existing rule. Its six stages
are represented by the tables in
[the example](no-global-keyword/definition.toml).

| Table | Required content |
| --- | --- |
| probe | Prose conjecture and positive and negative source probes |
| lean | Lean statement file and its qualified declaration |
| rendition | LaTeX and prose explaining the same conjecture and its scope |
| proof | no-evidence with a reason, or checked with the observed Lean version and command, the conjecture declaration, and SHA-256 bindings for the statement, proof artifact, and transcript |
| checker | Engine and the original rule input used by the generated Rust checker |
| rrsi | pending with a reason, or observed with the regular campaign ID, checker SHA-256, and distinct practice and exam receipt files and their SHA-256 digests |

The generated Rust factory passes the complete existing TOML to Ratchets'
Tree-sitter engine. This preserves the language, query, rule ID, severity,
description, and executor behavior. The generated source records SHA-256
digests for the generator, rule input, and Lean statement. The normal Ratchets
loaders still read the original TOML and preserve override precedence.

The validator checks evidence states and digest bindings. Review of the actual
tool transcript and campaign receipts establishes whether those claims are
supported. The scaffold records no proof evidence and a pending regular RRSI
practice and exam campaign. The local probes only exercise the checker.

## Validate and regenerate

Run from the repository root with the usual Rust tools and sha256sum.

    cargo run --example liquid_proto
    cargo test --example liquid_proto
    cargo nextest run --test liquid_proto_tests

The example validates the definition, runs the prose probes through the original
rule input, and verifies the generated Rust source and inventory. The integration
test compares complete generated and embedded legacy diagnostics and checks
two declarations, a string, and a comment. Regenerate and validate after
changing scaffold inputs.

    cargo run --example liquid_proto -- --write
    cargo run --example liquid_proto

When Lean is available, check the statement from the repository root.

    lean --version
    lean docs/liquid-proto/no-global-keyword/Statement.lean

That command elaborates the conjecture. To record checked proof evidence, prove
the proposition against the bound statement and capture the actual Lean run,
including an axiom check on the proof theorem, with the version and digests of the
statement, proof artifact, and transcript.

## Inventory and proposed partitions

[inventory.tsv](inventory.tsv) lists the 74 built-in rules and the one built-in
set. It records each TOML ID, exact source path, and assigned partition. The
validator compares the inventory against both the source directory and embedded
registrations across features.

| Partition | Rules | Proposed scope |
| --- | ---: | --- |
| scaffold | 1 | Python AST no-global-keyword |
| python-ast | 22 | Remaining Python AST rules |
| python-regex-1 | 11 | Python regex IDs lexically below no-import-datetime |
| python-regex-2 | 11 | Python regex IDs from no-import-datetime through IDs below no-os-path-join |
| python-regex-3 | 21 | Python regex IDs at or above no-os-path-join |
| rust-ast | 5 | Rust AST rules |
| common-regex | 2 | Common regex rules |
| typescript-ast | 1 | TypeScript AST rule |

Use the exact inventory rows as the handoff for each fleet worker. Assign a rule
to one worker by its source path. Each worker owns the sidecars for its assigned
rules. Shared schema and generator changes need a single owner, and the set
metadata row remains outside rule migration. The proposed fleet covers the 73
remaining rules.
