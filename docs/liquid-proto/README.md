# Liquid Proto ratchet definitions

[ratchet.proto](ratchet.proto) defines the six stages of a version 1 ratchet.
It imports the canonical CSF Liquid Proto refinements from
`liquidproto/v1/refinement.proto`. The
[`no-global-keyword` fixture](no-global-keyword/definition.json) and the
[`no-unlabeled-type-ignore` fixture](no-unlabeled-type-ignore/definition.json)
are ProtoJSON instances of `ratchets.liquid.v1.RatchetDefinition`.

| Stage | Required content |
| --- | --- |
| Probe | Prose conjecture with positive and negative source probes |
| Lean | Lean statement file and its qualified declaration |
| Rendition | LaTeX and prose explaining the conjecture and its scope |
| Proof | `noEvidence` with a reason, or `checked` with the observed Lean version and command, the conjecture declaration, and SHA-256 digests for the statement, proof artifact, and transcript |
| Checker | Engine, rule ID, description, severity, and one matcher |
| RRSI | `pending` with a reason, or `observed` with the regular campaign ID, checker SHA-256, and distinct practice and exam receipts and their SHA-256 digests |

The generator translates the matcher and metadata into TOML input for the
production matcher parser. The Python built-in loader uses the generated AST
checker and [its original TOML](no-global-keyword/legacy.toml) serves as the
parity fixture. The regex example compares the generated input with the
[existing built-in TOML](../../builtin-ratchets/python/regex/no-unlabeled-type-ignore.toml).
Its built-in registration still points to that TOML. The
generated source records SHA-256 digests of the schema, translated checker
input, generator, and Lean statement. Updating an evidence state leaves the
generated checker digest stable, so an observed campaign can bind to the exact
checker it evaluated.

The scaffold records `noEvidence` and a pending regular RRSI practice and exam
campaign. The Rust validator requires all six stages and checks each selected
evidence state's fields and digest bindings. Establishing a checked proof or an
observed campaign requires reviewing the actual Lean transcript or campaign
receipts. The source probes exercise the checker.

## Matcher fields

`tree-sitter-ast` uses `matcher` with `language`, `query`, and optional
`postFilter`. `resharp` uses `regexMatcher` with the original `pattern` string
and optional `languages`. Write a language list as
`"languages": {"values": ["python"]}`. Omit the field when the TOML omits it.
An empty object preserves an explicit empty language list. Both forms apply
to every recognized source language.

Both matchers accept optional `include` and `exclude` filters. Use
`{"pattern": "@python_tests"}` for a scalar or
`{"patterns": {"values": ["src/**", "tests/**"]}}` for an array. Use
`{"patterns": {}}` for an explicit empty array. Omit a filter when the original
TOML omits it. Preserve pattern references and matcher text verbatim after
decoding TOML string escaping.

The source probes use `probe.py` by default. Set `probe.filePath` to a
repository-relative path that satisfies the rule's languages and filters.
The positive probe must produce at least one diagnostic and the negative
probe must produce zero. The original AST scaffold requires exactly one
positive diagnostic.

## Validate and regenerate

Run from the repository root. The schema gate requires `protoc`,
`protoc-gen-liquidproto` from the CSF Liquid Proto toolchain, `buf`, and `jq`
on PATH. Set `CSF_SOURCE` to the CSF source root.

    sh docs/liquid-proto/check-schema.sh "$CSF_SOURCE/pkg"

The schema gate checks stage presence and oneof selection, compiles the
annotated schema with the Liquid Proto plugin, and round-trips both fixtures
through the compiled descriptor. The comparison catches fields dropped during
conversion. The Rust gate also checks the matcher and engine pairing, executes
the probes, verifies evidence payloads and bindings, and checks the generated
artifacts.

    cargo run --example liquid_proto
    cargo test --example liquid_proto
    cargo nextest run --test liquid_proto_tests

The integration tests compare metadata and complete diagnostics against the
legacy rules through the production matcher implementations. Regenerate the
checkers after changing the schema, generator, or a scaffold definition.

    cargo run --example liquid_proto -- --write

To work on a single definition, pass its path to both commands.

    sh docs/liquid-proto/check-schema.sh "$CSF_SOURCE/pkg" path/to/definition.json
    cargo run --example liquid_proto -- --write path/to/definition.json
    cargo run --example liquid_proto -- path/to/definition.json

The schema gate accepts multiple definition paths in one run. The Rust
command with an explicit definition path acts only on that rule and uses
`checker.rs` beside the definition. Pass `--output path/to/checker.rs` to
select a different checker path. Keep Lean, rendition, and evidence
references in definitions relative to the repository root.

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

Use the exact inventory rows as the handoff for each fleet worker. Assign each
rule to one worker by source path. Each worker owns its rule directories,
including the definition, statement, rendition, and generated checker. Workers
can use the single-definition commands to validate those artifacts without
updating the shared schema, generator, inventory, or built-in registrations.
Compare the generated metadata and complete diagnostics with the original
TOML before handing off the artifacts. The fleet covers the 73 remaining
built-ins, including the regex rule used for parity. The set metadata row
remains outside rule migration.
