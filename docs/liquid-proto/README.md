# Liquid Proto ratchet definitions

[ratchet.proto](ratchet.proto) defines the six stages of a version 1 ratchet.
It imports the canonical CSF Liquid Proto refinements from
`liquidproto/v1/refinement.proto`. The
[`no-global-keyword` fixture](no-global-keyword/definition.json) is a ProtoJSON
instance of `ratchets.liquid.v1.RatchetDefinition`.

| Stage | Required content |
| --- | --- |
| Probe | Prose conjecture with positive and negative source probes |
| Lean | Lean statement file and its qualified declaration |
| Rendition | LaTeX and prose explaining the conjecture and its scope |
| Proof | `noEvidence` with a reason, or `checked` with the observed Lean version and command, the conjecture declaration, and SHA-256 digests for the statement, proof artifact, and transcript |
| Checker | Engine, rule ID, description, severity, language, and Tree-sitter query |
| RRSI | `pending` with a reason, or `observed` with the regular campaign ID, checker SHA-256, and distinct practice and exam receipts and their SHA-256 digests |

The generator translates the fixture's matcher and metadata into the embedded
Rust checker's input. The normal Python built-in loader uses that generated
input with the existing Tree-sitter executor. The
[original TOML](no-global-keyword/legacy.toml) serves as the parity fixture. The
generated source records SHA-256 digests of the schema, translated checker
input, generator, and Lean statement. Updating an evidence state leaves the
generated checker digest stable, so an observed campaign can bind to the exact
checker it evaluated.

The scaffold records `noEvidence` and a pending regular RRSI practice and exam
campaign. The Rust validator requires all six stages and checks each selected
evidence state's fields and digest bindings. Establishing a checked proof or an
observed campaign requires reviewing the actual Lean transcript or campaign
receipts. The source probes exercise the checker.

## Validate and regenerate

Run from the repository root. The schema gate requires `protoc`,
`protoc-gen-liquidproto` from the CSF Liquid Proto toolchain, `buf`, and `jq`
on PATH. Set `CSF_SOURCE` to the CSF source root.

    sh docs/liquid-proto/check-schema.sh "$CSF_SOURCE/pkg"

The gate compiles the annotated schema with the Liquid Proto plugin and
round-trips the fixture through the compiled descriptor. The comparison catches
fields dropped during conversion. The Rust gate checks presence and
repository-specific constraints, including evidence payloads inside the
`oneof` fields.

    cargo run --example liquid_proto
    cargo test --example liquid_proto
    cargo nextest run --test liquid_proto_tests

The integration test compares metadata and complete diagnostics with the
legacy fixture using the same production entry point that loads the generated
rule. Regenerate the checker after changing the schema or fixture.

    cargo run --example liquid_proto -- --write

When Lean is available, check the statement from the repository root.

    lean --version
    lean docs/liquid-proto/no-global-keyword/Statement.lean

The command elaborates the conjecture. To record checked proof evidence, prove
the proposition against the bound statement and capture the actual Lean run,
including an axiom check on the proof theorem, with the version and digests of
the statement, proof artifact, and transcript.

## Inventory and proposed partitions

[inventory.tsv](inventory.tsv) lists the 74 built-in rules and the one built-in
set. It records each ID, its original TOML source path, and assigned partition. The
validator compares the inventory against both the source directory and embedded
registrations across features. The scaffold row keeps the original path for
provenance and maps it to the relocated parity fixture and generated registration.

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
to one worker by its source path. Each worker owns the ProtoJSON fixtures for
its assigned rules. Shared schema and generator changes need a single owner, and the set
metadata row remains outside rule migration. The proposed fleet covers the 73
remaining rules.
