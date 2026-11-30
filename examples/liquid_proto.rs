#![forbid(unsafe_code)]

use ratchets::rules::{AstRule, ExecutionContext, Rule};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fs;
use std::io::Write;
use std::path::{Component, Path};
use std::process::{Command, Output, Stdio};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

const SCAFFOLD: &str = "docs/liquid-proto/no-global-keyword";
const DEFINITION: &str = "docs/liquid-proto/no-global-keyword/definition.toml";
const INVENTORY: &str = "docs/liquid-proto/inventory.tsv";
const RULES: &str = "builtin-ratchets";
const SETS: &str = "builtin-ratchets/sets";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Definition {
    schema_version: u32,
    rule_id: String,
    probe: Probe,
    lean: Lean,
    rendition: Rendition,
    proof: Proof,
    checker: Checker,
    rrsi: Campaign,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Probe {
    conjecture: String,
    positive_example: String,
    negative_example: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Lean {
    statement: String,
    declaration: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Rendition {
    artifact: String,
}

#[derive(Deserialize)]
#[serde(tag = "status", rename_all = "kebab-case", deny_unknown_fields)]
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
#[serde(deny_unknown_fields)]
struct Checker {
    engine: String,
    rule_input: String,
}

#[derive(Deserialize)]
#[serde(tag = "status", rename_all = "kebab-case", deny_unknown_fields)]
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
    parse_sha256(output, "could not hash the generated checker")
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
        !definition.probe.conjecture.trim().is_empty(),
        "missing prose conjecture",
    )?;
    let statement = read_artifact(root, &definition.lean.statement)?;
    require(
        definition.lean.declaration == "LiquidProto.noGlobalKeywordConjecture"
            && statement.contains("def noGlobalKeywordConjecture : Prop"),
        "expected the modeled Lean conjecture declaration",
    )?;
    read_artifact(root, &definition.rendition.artifact)?;
    validate_proof(root, definition)?;

    let input = &definition.checker.rule_input;
    let rule_source = read_artifact(root, input)?;
    let rule = AstRule::from_toml(&rule_source)?;
    let toml: toml::Value = toml::from_str(&rule_source)?;
    require(
        definition.checker.engine == "tree-sitter-ast"
            && definition.rule_id == "no-global-keyword"
            && definition.rule_id == rule.id().as_str()
            && input == "builtin-ratchets/python/ast/no-global-keyword.toml"
            && toml["match"]["language"].as_str() == Some("python")
            && toml["match"]["query"].as_str().map(str::trim)
                == Some("(global_statement) @violation")
            && toml["match"]
                .as_table()
                .is_some_and(|table| table.len() == 2),
        "checker input no longer matches the scope of the Lean conjecture",
    )?;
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
            "legacy checker did not satisfy the prose probes",
        )?;
    }

    let input_digest = sha256(root, input)?;
    let statement_digest = sha256(root, &definition.lean.statement)?;
    let generator_digest = sha256(root, generator)?;
    Ok(format!(
        r#"// Generated by {generator}. Regenerate with the Liquid Proto Cargo example.
// Generator SHA-256 {generator_digest}
// Rule input SHA-256 {input_digest}
// Lean statement SHA-256 {statement_digest}
use ratchets::RuleError;
use ratchets::rules::AstRule;

pub fn checker() -> Result<AstRule, RuleError> {{
    AstRule::from_toml(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/{input}"
    )))
}}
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

fn inventory(root: &Path) -> Result<String> {
    let mut paths = BTreeSet::new();
    collect_tomls(&root.join(RULES), &mut paths, root)?;
    let embedded_source = fs::read_to_string(root.join("src/rules/builtin.rs"))?;
    let embedded: Vec<_> = embedded_source
        .split("include_str!(\"../../")
        .skip(1)
        .filter_map(|part| part.split('"').next())
        .filter(|path| path.starts_with("builtin-ratchets/"))
        .collect();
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
        let source: toml::Value = toml::from_str(&fs::read_to_string(root.join(path))?)?;
        let kind = if path.starts_with(SETS) {
            "set"
        } else {
            "rule"
        };
        let id = source[kind]["id"].as_str().ok_or("missing builtin ID")?;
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
    let definition: Definition = toml::from_str(&fs::read_to_string(root.join(DEFINITION))?)?;
    let checker_path = format!("{SCAFFOLD}/checker.rs");
    let checker = generate_checker(root, file!(), &definition)?;
    let inventory = inventory(root)?;
    validate_campaign(root, &definition.rrsi, &checker)?;
    materialize(root, &checker_path, &checker, write)?;
    materialize(root, INVENTORY, &inventory, write)?;
    println!(
        "Validated Liquid Proto definition for {}",
        definition.rule_id
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn absent_evidence_states_reject_receipt_fields() {
        let proof = "status = 'no-evidence'\nreason = 'Lean unavailable'\n";
        assert!(toml::from_str::<Proof>(proof).is_ok());
        assert!(toml::from_str::<Proof>(&format!("{proof}artifact = 'proof.olean'")).is_err());

        let campaign = "status = 'pending'\nreason = 'No campaign ran'\n";
        assert!(toml::from_str::<Campaign>(campaign).is_ok());
        assert!(toml::from_str::<Campaign>(&format!("{campaign}campaign_id = 'example'")).is_err());
    }

    #[test]
    fn evidence_states_require_bindings() {
        assert!(toml::from_str::<Proof>("status = 'checked'\nreason = 'example'").is_err());
        assert!(
            toml::from_str::<Campaign>("status = 'observed'\ncampaign_id = 'example'").is_err()
        );
    }
}
