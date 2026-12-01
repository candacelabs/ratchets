#![forbid(unsafe_code)]

use clap::Parser;
use ratchets::engine::file_walker::LanguageDetector;
use ratchets::rules::{AstRule, ExecutionContext, RegexRule, Rule, builtin_ast_rule_context};
use ratchets::types::Language;
use serde::{Deserialize, Serialize, Serializer};
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fs;
use std::io::Write;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Output, Stdio};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

const SCHEMA: &str = "docs/liquid-proto/ratchet.proto";
const DEFINITION: &str = "docs/liquid-proto/no-global-keyword/definition.json";
const REGEX_DEFINITION: &str = "docs/liquid-proto/no-unlabeled-type-ignore/definition.json";
const INVENTORY: &str = "docs/liquid-proto/inventory.tsv";
const LEGACY_SCAFFOLD_RULE: &str = "builtin-ratchets/python/ast/no-global-keyword.toml";
const LEGACY_SCAFFOLD_FIXTURE: &str = "docs/liquid-proto/no-global-keyword/legacy.toml";
const RULES: &str = "builtin-ratchets";
const SETS: &str = "builtin-ratchets/sets";

#[derive(Parser)]
struct Args {
    /// ProtoJSON definition to check. Defaults to both scaffold fixtures and the inventory.
    definition: Option<PathBuf>,
    /// Generated checker path. Defaults to checker.rs beside the selected definition.
    #[arg(long, requires = "definition")]
    output: Option<PathBuf>,
    /// Write generated artifacts instead of checking them.
    #[arg(long)]
    write: bool,
}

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
    file_path: Option<String>,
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
    matcher: Option<AstMatcher>,
    regex_matcher: Option<RegexMatcher>,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RuleMetadata {
    id: String,
    description: String,
    severity: String,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct AstMatcher {
    language: Language,
    query: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    include: Option<GlobFilter>,
    #[serde(skip_serializing_if = "Option::is_none")]
    exclude: Option<GlobFilter>,
    #[serde(
        rename(deserialize = "postFilter"),
        skip_serializing_if = "Option::is_none"
    )]
    post_filter: Option<String>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct RegexMatcher {
    pattern: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    languages: Option<Languages>,
    #[serde(skip_serializing_if = "Option::is_none")]
    include: Option<GlobFilter>,
    #[serde(skip_serializing_if = "Option::is_none")]
    exclude: Option<GlobFilter>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Languages {
    #[serde(default)]
    values: Vec<Language>,
}

impl Serialize for Languages {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        self.values.serialize(serializer)
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
enum GlobFilter {
    Pattern(String),
    Patterns {
        #[serde(default)]
        values: Vec<String>,
    },
}

impl Serialize for GlobFilter {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        match self {
            Self::Pattern(pattern) => pattern.serialize(serializer),
            Self::Patterns { values } => values.serialize(serializer),
        }
    }
}

#[derive(Serialize)]
struct CheckerInput<'a, M> {
    rule: &'a RuleMetadata,
    #[serde(rename = "match")]
    matcher: &'a M,
}

impl Checker {
    fn checker_input<M: Serialize>(&self, matcher: &M) -> Result<String> {
        Ok(toml::to_string(&CheckerInput {
            rule: &self.rule,
            matcher,
        })?)
    }

    fn compile(&self) -> Result<(String, Box<dyn Rule>)> {
        require(
            !self.rule.description.trim().is_empty(),
            "missing rule description",
        )?;
        match (self.engine.as_str(), &self.matcher, &self.regex_matcher) {
            ("tree-sitter-ast", Some(matcher), None) => {
                require(!matcher.query.trim().is_empty(), "missing AST query")?;
                let source = self.checker_input(matcher)?;
                let context = builtin_ast_rule_context();
                let rule = AstRule::from_toml_with_context(&source, Some(&context))?;
                Ok((source, Box::new(rule)))
            }
            ("resharp", None, Some(matcher)) => {
                require(!matcher.pattern.is_empty(), "missing regex pattern")?;
                let source = self.checker_input(matcher)?;
                let rule = RegexRule::from_toml(&source)?;
                Ok((source, Box::new(rule)))
            }
            _ => Err("checker requires one matcher compatible with its engine".into()),
        }
    }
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

fn validate_ast_scaffold(definition: &Definition, statement: &str) -> Result<()> {
    require(
        definition.lean.declaration == "LiquidProto.noGlobalKeywordConjecture"
            && statement.contains("def noGlobalKeywordConjecture : Prop"),
        "expected the modeled Lean conjecture declaration",
    )?;
    require(
        definition.checker.rule.id == "no-global-keyword"
            && definition.checker.matcher.as_ref().is_some_and(|matcher| {
                matcher.language == Language::Python
                    && matcher.query.trim() == "(global_statement) @violation"
            }),
        "checker input no longer matches the scope of the Lean conjecture",
    )
}

fn generate_checker(
    root: &Path,
    generator: &str,
    definition: &Definition,
    ast_scaffold: bool,
) -> Result<String> {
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
    if ast_scaffold {
        validate_ast_scaffold(definition, &statement)?;
    }
    require(
        !definition.lean.declaration.trim().is_empty(),
        "missing Lean conjecture declaration",
    )?;
    read_artifact(root, &definition.rendition.artifact)?;
    validate_proof(root, definition)?;

    let (rule_source, rule) = definition.checker.compile()?;
    let file_path = artifact_path(definition.probe.file_path.as_deref().unwrap_or("probe.py"))?;
    let language = LanguageDetector::new().detect(file_path);
    require(
        language.is_some_and(|language| {
            rule.languages().is_empty() || rule.languages().contains(&language)
        }),
        "probe file path does not match the rule's languages",
    )?;
    for (content, expect_match) in [
        (&definition.probe.positive_example, true),
        (&definition.probe.negative_example, false),
    ] {
        let context = ExecutionContext {
            file_path,
            content,
            ast: None,
            region_resolver: None,
        };
        let count = rule.execute(&context).len();
        let meets_expectation = match (expect_match, ast_scaffold) {
            (false, _) => count == 0,
            (true, true) => count == 1,
            (true, false) => count > 0,
        };
        require(
            meets_expectation,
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

fn materialize(path: &Path, expected: &str, write: bool) -> Result<()> {
    if write {
        fs::write(path, expected)?;
    } else {
        require(
            fs::read_to_string(path)? == expected,
            &format!("{} differs from generated output", path.display()),
        )?;
    }
    Ok(())
}

fn process_definition(
    root: &Path,
    input: &Path,
    output: Option<&Path>,
    write: bool,
) -> Result<String> {
    let definition: Definition = serde_json::from_str(&fs::read_to_string(input)?)?;
    let checker = generate_checker(root, file!(), &definition, input == root.join(DEFINITION))?;
    validate_campaign(root, &definition.rrsi, &checker)?;
    let default_output = input.with_file_name("checker.rs");
    materialize(output.unwrap_or(&default_output), &checker, write)?;
    let id = definition.checker.rule.id;
    println!("Validated Liquid Proto definition for {id}");
    Ok(id)
}

fn main() -> Result<()> {
    let args = Args::parse();
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if let Some(input) = args.definition {
        process_definition(root, &input, args.output.as_deref(), args.write)?;
    } else {
        let scaffold_id = process_definition(root, &root.join(DEFINITION), None, args.write)?;
        process_definition(root, &root.join(REGEX_DEFINITION), None, args.write)?;
        let inventory = inventory(root, &scaffold_id)?;
        materialize(&root.join(INVENTORY), &inventory, args.write)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_missing_stages_and_unset_evidence() -> Result<()> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let fixture: serde_json::Value = serde_json::from_str(&read_artifact(root, DEFINITION)?)?;
        for stage in ["probe", "lean", "rendition", "proof", "checker", "rrsi"] {
            let mut incomplete = fixture.clone();
            incomplete
                .as_object_mut()
                .ok_or("expected definition object")?
                .remove(stage);
            let error = serde_json::from_value::<Definition>(incomplete)
                .err()
                .ok_or("accepted missing stage")?;
            assert!(error.to_string().contains(stage), "{error}");
        }
        for stage in ["proof", "rrsi"] {
            let mut unset = fixture.clone();
            unset[stage] = serde_json::json!({});
            assert!(
                serde_json::from_value::<Definition>(unset).is_err(),
                "{stage}"
            );
        }
        Ok(())
    }

    #[test]
    fn matcher_must_agree_with_engine() -> Result<()> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let fixture: serde_json::Value =
            serde_json::from_str(&read_artifact(root, REGEX_DEFINITION)?)?;
        for matcher in [
            serde_json::json!({
                "engine": "resharp",
                "rule": fixture["checker"]["rule"],
            }),
            serde_json::json!({
                "engine": "tree-sitter-ast",
                "rule": fixture["checker"]["rule"],
                "regexMatcher": fixture["checker"]["regexMatcher"],
            }),
            serde_json::json!({
                "engine": "resharp",
                "rule": fixture["checker"]["rule"],
                "regexMatcher": fixture["checker"]["regexMatcher"],
                "matcher": { "language": "python", "query": "(global_statement) @violation" },
            }),
        ] {
            let checker: Checker = serde_json::from_value(matcher)?;
            assert!(checker.compile().is_err());
        }
        Ok(())
    }

    #[test]
    fn writes_only_the_requested_checker_and_preserves_regex_filters() -> Result<()> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut fixture: serde_json::Value =
            serde_json::from_str(&read_artifact(root, REGEX_DEFINITION)?)?;
        fixture["probe"]["filePath"] = serde_json::json!("src/example.py");
        fixture["checker"]["regexMatcher"]["languages"] = serde_json::json!({});
        fixture["checker"]["regexMatcher"]["include"] = serde_json::json!({"pattern": "src/**"});
        fixture["checker"]["regexMatcher"]["exclude"] =
            serde_json::json!({"patterns": {"values": ["src/tests/**"]}});
        let definition: Definition = serde_json::from_value(fixture.clone())?;
        let (source, rule) = definition.checker.compile()?;
        let source: toml::Value = toml::from_str(&source)?;
        assert_eq!(source["match"]["languages"].as_array(), Some(&Vec::new()));
        assert_eq!(source["match"]["include"].as_str(), Some("src/**"));
        assert_eq!(
            source["match"]["exclude"].as_array(),
            Some(&vec!["src/tests/**".into()])
        );
        let content = &definition.probe.positive_example;
        for (file_path, count) in [
            ("src/example.py", 1),
            ("src/tests/example.py", 0),
            ("example.py", 0),
        ] {
            let context = ExecutionContext {
                file_path: Path::new(file_path),
                content,
                ast: None,
                region_resolver: None,
            };
            assert_eq!(rule.execute(&context).len(), count);
        }

        let directory = tempfile::tempdir()?;
        let definition_path = directory.path().join("rule definition.json");
        let output = directory.path().join("custom-checker.rs");
        fs::write(&definition_path, serde_json::to_string(&fixture)?)?;
        process_definition(root, &definition_path, Some(&output), true)?;
        process_definition(root, &definition_path, Some(&output), false)?;
        assert!(!definition_path.with_file_name("checker.rs").exists());
        assert_eq!(fs::read_dir(directory.path())?.count(), 2);
        Ok(())
    }

    #[test]
    fn preserves_ast_pattern_references_and_post_filters() -> Result<()> {
        let checker: Checker = serde_json::from_value(serde_json::json!({
            "engine": "tree-sitter-ast",
            "rule": {
                "id": "no-inline-functions",
                "description": "Functions should not be defined inside other functions in non-test code. Extract them as top-level functions or methods",
                "severity": "warning",
            },
            "matcher": {
                "language": "python",
                "query": "(function_definition) @violation\n",
                "exclude": { "pattern": "@python_tests" },
                "postFilter": "nested_in_function_definition",
            },
        }))?;
        let (source, generated) = checker.compile()?;
        let legacy = include_str!("../builtin-ratchets/python/ast/no-inline-functions.toml");
        assert_eq!(
            toml::from_str::<toml::Value>(&source)?,
            toml::from_str::<toml::Value>(legacy)?
        );
        for (path, count) in [("example.py", 1), ("tests/test_example.py", 0)] {
            let context = ExecutionContext {
                file_path: Path::new(path),
                content: "def outer():\n    def inner():\n        pass\n",
                ast: None,
                region_resolver: None,
            };
            assert_eq!(generated.execute(&context).len(), count);
        }
        Ok(())
    }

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

        let checker = generate_checker(root, file!(), &pending, true)?;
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
        let observed_checker = generate_checker(root, file!(), &observed, true)?;
        assert_eq!(observed_checker, checker);
        validate_campaign(root, &observed.rrsi, &observed_checker)
    }
}
