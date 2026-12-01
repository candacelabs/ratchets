#![forbid(unsafe_code)]

use ratchets::rules::{AstRule, ExecutionContext, Rule};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fs;
use std::io::Write;
use std::path::{Component, Path};
use std::process::{Command, Output, Stdio};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

const SCAFFOLD: &str = "docs/liquid-proto/no-global-keyword";
const SCHEMA: &str = "docs/liquid-proto/ratchet.proto";
const DEFINITION: &str = "docs/liquid-proto/no-global-keyword/definition.json";
const INVENTORY: &str = "docs/liquid-proto/inventory.tsv";
const LEGACY_SCAFFOLD_RULE: &str = "builtin-ratchets/python/ast/no-global-keyword.toml";
const LEGACY_SCAFFOLD_FIXTURE: &str = "docs/liquid-proto/no-global-keyword/legacy.toml";
const RULES: &str = "builtin-ratchets";
const SETS: &str = "builtin-ratchets/sets";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Definition {
    schema_version: u32,
    probe: Probe,
    lean: Lean,
    rendition: Rendition,
    proof: Proof,
    checker: Checker,
    rrsi: Campaign,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Probe {
    conjecture: String,
    positive_example: String,
    negative_example: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Lean {
    statement: String,
    declaration: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Rendition {
    artifact: String,
}

#[derive(Deserialize)]
#[serde(
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
enum Proof {
    NoEvidence {
        reason: String,
    },
    Checked {
        lean_version: String,
        command: String,
        declaration: String,
        statement_sha256: String,
        artifact: String,
        artifact_sha256: String,
        transcript: String,
        transcript_sha256: String,
    },
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Checker {
    engine: String,
    rule: RuleMetadata,
    matcher: AstMatcher,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RuleMetadata {
    id: String,
    description: String,
    severity: String,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct AstMatcher {
    language: String,
    query: String,
}

#[derive(Serialize)]
struct AstInput<'a> {
    rule: &'a RuleMetadata,
    #[serde(rename = "match")]
    matcher: &'a AstMatcher,
}

#[derive(Deserialize)]
#[serde(
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
enum Campaign {
    Pending {
        reason: String,
    },
    Observed {
        campaign_id: String,
        checker_sha256: String,
        practice_receipt: String,
        practice_receipt_sha256: String,
        exam_receipt: String,
        exam_receipt_sha256: String,
    },
}

fn require(condition: bool, message: &str) -> Result<()> {
    if !condition {
        return Err(message.into());
    }
    Ok(())
}

fn artifact_path(name: &str) -> Result<&Path> {
    let path = Path::new(name);
    require(
        !name.is_empty()
            && path
                .components()
                .all(|component| matches!(component, Component::Normal(_))),
        "artifact paths must be relative to the repository",
    )?;
    Ok(path)
}

fn read_artifact(root: &Path, name: &str) -> Result<String> {
    let content = fs::read_to_string(root.join(artifact_path(name)?))?;
    require(!content.trim().is_empty(), name)?;
    Ok(content)
}

fn sha256(root: &Path, name: &str) -> Result<String> {
    let path = artifact_path(name)?;
    require(fs::metadata(root.join(path))?.len() > 0, name)?;
    let output = Command::new("sha256sum")
        .current_dir(root)
        .arg("--")
        .arg(path)
        .output()?;
    parse_sha256(output, name)
}

fn sha256_bytes(content: &[u8]) -> Result<String> {
    let mut process = Command::new("sha256sum")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let mut input = process.stdin.take().ok_or("missing sha256sum stdin")?;
    let write = input.write_all(content);
    drop(input);
    let output = process.wait_with_output()?;
    write?;
    parse_sha256(output, "could not hash the checker bytes")
}

fn parse_sha256(output: Output, name: &str) -> Result<String> {
    require(output.status.success(), name)?;
    let output = String::from_utf8(output.stdout)?;
    let digest = output
        .split_whitespace()
        .next()
        .ok_or("sha256sum returned an empty result")?;
    require(
        digest.len() == 64 && digest.bytes().all(|byte| byte.is_ascii_hexdigit()),
        "sha256sum returned an invalid digest",
    )?;
    Ok(digest.to_owned())
}

fn validate_proof(root: &Path, definition: &Definition) -> Result<()> {
    match &definition.proof {
        Proof::NoEvidence { reason } => require(!reason.trim().is_empty(), "missing proof reason"),
        Proof::Checked {
            lean_version,
            command,
            declaration,
            statement_sha256,
            artifact,
            artifact_sha256,
            transcript,
            transcript_sha256,
        } => {
            require(
                lean_version.starts_with("Lean (version ") && !command.trim().is_empty(),
                "checked proof requires the observed Lean version and invocation",
            )?;
            require(
                declaration == &definition.lean.declaration
                    && statement_sha256 == &sha256(root, &definition.lean.statement)?,
                "checked proof is bound to a different statement",
            )?;
            require(
                artifact_sha256 == &sha256(root, artifact)?
                    && transcript_sha256 == &sha256(root, transcript)?,
                "checked proof files no longer match the recorded digests",
            )
        }
    }
}

fn validate_campaign(root: &Path, campaign: &Campaign, checker: &str) -> Result<()> {
    match campaign {
        Campaign::Pending { reason } => {
            require(!reason.trim().is_empty(), "missing campaign reason")
        }
        Campaign::Observed {
            campaign_id,
            checker_sha256,
            practice_receipt,
            practice_receipt_sha256,
            exam_receipt,
            exam_receipt_sha256,
        } => {
            require(
                !campaign_id.trim().is_empty() && practice_receipt != exam_receipt,
                "campaign requires an ID and distinct practice and exam receipts",
            )?;
            require(
                checker_sha256 == &sha256_bytes(checker.as_bytes())?,
                "campaign is bound to a different checker",
            )?;
            require(
                practice_receipt_sha256 == &sha256(root, practice_receipt)?
                    && exam_receipt_sha256 == &sha256(root, exam_receipt)?,
                "campaign files no longer match the recorded digests",
            )
        }
    }
}

fn generate_checker(root: &Path, generator: &str, definition: &Definition) -> Result<String> {
    require(
        definition.schema_version == 1,
        "unsupported definition schema",
    )?;
    require(
        !definition.probe.conjecture.trim().is_empty()
            && !definition.probe.positive_example.is_empty()
            && !definition.probe.negative_example.is_empty(),
        "missing prose conjecture or source probe",
    )?;
    let statement = read_artifact(root, &definition.lean.statement)?;
    require(
        definition.lean.declaration == "LiquidProto.noGlobalKeywordConjecture"
            && statement.contains("def noGlobalKeywordConjecture : Prop"),
        "expected the modeled Lean conjecture declaration",
    )?;
    read_artifact(root, &definition.rendition.artifact)?;
    validate_proof(root, definition)?;

    let checker = &definition.checker;
    require(
        checker.engine == "tree-sitter-ast"
            && checker.rule.id == "no-global-keyword"
            && !checker.rule.description.trim().is_empty()
            && checker.matcher.language == "python"
            && checker.matcher.query.trim() == "(global_statement) @violation",
        "checker input no longer matches the scope of the Lean conjecture",
    )?;
    let rule_source = toml::to_string(&AstInput {
        rule: &checker.rule,
        matcher: &checker.matcher,
    })?;
    let rule = AstRule::from_toml(&rule_source)?;
    for (content, expected_count) in [
        (&definition.probe.positive_example, 1),
        (&definition.probe.negative_example, 0),
    ] {
        let context = ExecutionContext {
            file_path: Path::new("probe.py"),
            content,
            ast: None,
            region_resolver: None,
        };
        require(
            rule.execute(&context).len() == expected_count,
            "checker did not satisfy the prose probes",
        )?;
    }

    let schema_digest = sha256(root, SCHEMA)?;
    let rule_digest = sha256_bytes(rule_source.as_bytes())?;
    let statement_digest = sha256(root, &definition.lean.statement)?;
    let generator_digest = sha256(root, generator)?;
    Ok(format!(
        r#"// Generated by {generator}. Regenerate with the Liquid Proto Cargo example.
// Generator SHA-256 {generator_digest}
// Liquid Proto schema SHA-256 {schema_digest}
// Checker input SHA-256 {rule_digest}
// Lean statement SHA-256 {statement_digest}
pub(super) const RULE: &str = {rule_source:?};
"#
    ))
}

fn collect_tomls(dir: &Path, paths: &mut BTreeSet<String>, root: &Path) -> Result<()> {
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            collect_tomls(&path, paths, root)?;
        } else if path
            .extension()
            .is_some_and(|extension| extension == "toml")
        {
            paths.insert(
                path.strip_prefix(root)?
                    .to_str()
                    .ok_or("non-UTF-8 rule source path")?
                    .replace('\\', "/"),
            );
        }
    }
    Ok(())
}

fn inventory(root: &Path, scaffold_id: &str) -> Result<String> {
    let mut paths = BTreeSet::new();
    collect_tomls(&root.join(RULES), &mut paths, root)?;
    let embedded_source = fs::read_to_string(root.join("src/rules/builtin.rs"))?;
    let mut embedded: Vec<_> = embedded_source
        .split("include_str!(\"../../")
        .skip(1)
        .filter_map(|part| part.split('"').next())
        .filter(|path| path.starts_with("builtin-ratchets/"))
        .collect();
    let registration = format!(r#"("{scaffold_id}", no_global_keyword::RULE)"#);
    require(
        embedded_source.matches(&registration).count() == 1,
        "expected one built-in registration for the generated scaffold checker",
    )?;
    embedded.push(LEGACY_SCAFFOLD_RULE);
    require(
        paths.insert(LEGACY_SCAFFOLD_RULE.to_owned()),
        "scaffold parity fixture must be outside the builtin rule directory",
    )?;
    require(
        paths.len() == embedded.len()
            && paths
                .iter()
                .map(String::as_str)
                .eq(BTreeSet::from_iter(embedded)),
        "embedded inventory and filesystem inventory differ",
    )?;

    let mut output = String::from("kind\tid\tpartition\tpath\n");
    let mut ids = BTreeSet::new();
    let mut groups = BTreeMap::new();
    for path in &paths {
        let source_path = if path == LEGACY_SCAFFOLD_RULE {
            LEGACY_SCAFFOLD_FIXTURE
        } else {
            path
        };
        let source: toml::Value = toml::from_str(&fs::read_to_string(root.join(source_path))?)?;
        let kind = if path.starts_with(SETS) {
            "set"
        } else {
            "rule"
        };
        let id = source[kind]["id"].as_str().ok_or("missing builtin ID")?;
        require(
            path != LEGACY_SCAFFOLD_RULE || id == scaffold_id,
            "scaffold parity fixture ID differs from the generated checker",
        )?;
        require(ids.insert((kind, id.to_owned())), "duplicate builtin ID")?;
        let group = partition(path, id)?;
        *groups.entry(group).or_insert(0) += 1;
        output.push_str(&format!("{kind}\t{id}\t{group}\t{path}\n"));
    }
    for (group, count) in groups {
        println!("{group} {count}");
    }
    Ok(output)
}

fn partition(path: &str, id: &str) -> Result<&'static str> {
    let parts: Vec<_> = path.split('/').collect();
    let group = match parts.as_slice() {
        [RULES, "sets", _] => "set-metadata",
        [RULES, "python", "ast", "no-global-keyword.toml"] => "scaffold",
        [RULES, "common", "regex", _] => "common-regex",
        [RULES, "python", "ast", _] => "python-ast",
        [RULES, "python", "regex", _] if id < "no-import-datetime" => "python-regex-1",
        [RULES, "python", "regex", _] if id < "no-os-path-join" => "python-regex-2",
        [RULES, "python", "regex", _] => "python-regex-3",
        [RULES, "rust", "ast", _] => "rust-ast",
        [RULES, "typescript", "ast", _] => "typescript-ast",
        _ => return Err(format!("no partition for {path}").into()),
    };
    Ok(group)
}

fn materialize(root: &Path, path: &str, expected: &str, write: bool) -> Result<()> {
    let target = root.join(path);
    if write {
        fs::write(target, expected)?;
    } else {
        require(
            fs::read_to_string(target)? == expected,
            &format!("{path} differs from generated output"),
        )?;
    }
    Ok(())
}

fn main() -> Result<()> {
    let write = match std::env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [] => false,
        [flag] if flag == "--write" => true,
        _ => return Err("usage: cargo run --example liquid_proto -- [--write]".into()),
    };
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let definition: Definition = serde_json::from_str(&read_artifact(root, DEFINITION)?)?;
    let scaffold_id = &definition.checker.rule.id;
    let checker_path = format!("{SCAFFOLD}/checker.rs");
    let checker = generate_checker(root, file!(), &definition)?;
    let inventory = inventory(root, scaffold_id)?;
    validate_campaign(root, &definition.rrsi, &checker)?;
    materialize(root, &checker_path, &checker, write)?;
    materialize(root, INVENTORY, &inventory, write)?;
    println!("Validated Liquid Proto definition for {scaffold_id}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn absent_evidence_states_reject_receipt_fields() {
        assert!(serde_json::from_str::<Proof>(r#"{"noEvidence":{"reason":"No proof"}}"#).is_ok());
        assert!(
            serde_json::from_str::<Proof>(
                r#"{"noEvidence":{"reason":"No proof","artifact":"proof.olean"}}"#
            )
            .is_err()
        );
        assert!(
            serde_json::from_str::<Campaign>(r#"{"pending":{"reason":"No campaign"}}"#).is_ok()
        );
        assert!(
            serde_json::from_str::<Campaign>(
                r#"{"pending":{"reason":"No campaign","campaignId":"example"}}"#
            )
            .is_err()
        );
    }

    #[test]
    fn evidence_states_require_bindings() {
        assert!(serde_json::from_str::<Proof>(r#"{"checked":{}}"#).is_err());
        assert!(
            serde_json::from_str::<Campaign>(r#"{"observed":{"campaignId":"example"}}"#).is_err()
        );
    }

    #[test]
    fn observed_campaign_keeps_the_checker_binding() -> Result<()> {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let work = tempfile::tempdir()?;
        let root = work.path();
        let mut fixture: serde_json::Value =
            serde_json::from_str(&read_artifact(repo, DEFINITION)?)?;
        let pending: Definition = serde_json::from_value(fixture.clone())?;

        for path in [
            SCHEMA,
            DEFINITION,
            file!(),
            &pending.lean.statement,
            &pending.rendition.artifact,
        ] {
            let destination = root.join(path);
            fs::create_dir_all(destination.parent().ok_or("artifact missing parent")?)?;
            fs::copy(repo.join(path), destination)?;
        }

        let checker = generate_checker(root, file!(), &pending)?;
        let practice_receipt = "practice-receipt.txt";
        let exam_receipt = "exam-receipt.txt";
        fs::write(root.join(practice_receipt), "practice fixture")?;
        fs::write(root.join(exam_receipt), "exam fixture")?;
        fixture["rrsi"] = serde_json::json!({
            "observed": {
                "campaignId": "test-campaign",
                "checkerSha256": sha256_bytes(checker.as_bytes())?,
                "practiceReceipt": practice_receipt,
                "practiceReceiptSha256": sha256(root, practice_receipt)?,
                "examReceipt": exam_receipt,
                "examReceiptSha256": sha256(root, exam_receipt)?,
            }
        });
        fs::write(root.join(DEFINITION), serde_json::to_string(&fixture)?)?;

        let observed: Definition = serde_json::from_str(&read_artifact(root, DEFINITION)?)?;
        let observed_checker = generate_checker(root, file!(), &observed)?;
        assert_eq!(observed_checker, checker);
        validate_campaign(root, &observed.rrsi, &observed_checker)
    }
}
