#![forbid(unsafe_code)]

use ratchets::rules::{
    AstRule, ExecutionContext, RegexRule, Rule, load_builtin_ast_rules, load_builtin_regex_rules,
};
use std::path::Path;

#[cfg(feature = "lang-python")]
#[path = "../docs/liquid-proto/no-unlabeled-type-ignore/checker.rs"]
mod no_unlabeled_type_ignore;

#[cfg(feature = "lang-python")]
#[test]
fn generated_ast_checker_matches_legacy_rule() -> Result<(), Box<dyn std::error::Error>> {
    let legacy = AstRule::from_toml(include_str!(
        "fixtures/legacy-builtin/python/ast/no-global-keyword.toml"
    ))?;
    let checker = load_builtin_ast_rules()?
        .into_iter()
        .find(|(id, _)| id.as_str() == "no-global-keyword")
        .ok_or("missing generated built-in rule")?
        .1;

    assert_eq!(checker.id(), legacy.id());
    assert_eq!(checker.description(), legacy.description());
    assert_eq!(checker.severity(), legacy.severity());
    assert_eq!(checker.languages(), legacy.languages());

    for (source, expected) in [
        (
            "def update():\n    global state, count\n    global name\n",
            vec!["global state, count", "global name"],
        ),
        ("text = 'global state'\n# global state\n", vec![]),
    ] {
        let context = ExecutionContext {
            file_path: Path::new("example.py"),
            content: source,
            ast: None,
            region_resolver: None,
        };
        let actual = checker.execute(&context);
        assert_eq!(actual, legacy.execute(&context));
        let snippets: Vec<_> = actual
            .iter()
            .map(|violation| violation.snippet.as_str())
            .collect();
        assert_eq!(snippets, expected);
    }
    Ok(())
}

#[cfg(feature = "lang-python")]
#[test]
fn generated_regex_checker_matches_legacy_rule() -> Result<(), Box<dyn std::error::Error>> {
    let legacy_source =
        include_str!("fixtures/legacy-builtin/python/regex/no-unlabeled-type-ignore.toml");
    let generated_source = no_unlabeled_type_ignore::RULE;
    assert_eq!(
        toml::from_str::<toml::Value>(generated_source)?,
        toml::from_str::<toml::Value>(legacy_source)?
    );
    let legacy = RegexRule::from_toml(legacy_source)?;
    let generated = load_builtin_regex_rules()?
        .into_iter()
        .find(|(id, _)| id.as_str() == "no-unlabeled-type-ignore")
        .ok_or("missing generated built-in rule")?
        .1;
    assert_eq!(generated.id(), legacy.id());
    assert_eq!(generated.description(), legacy.description());
    assert_eq!(generated.severity(), legacy.severity());
    assert_eq!(generated.languages(), legacy.languages());

    for (source, expected) in [
        ("a = f() # type: ignore\nb = g() # type: ignore", 2),
        (
            "a = f() # type: ignore[assignment]\nb = g() # type: ignore[",
            0,
        ),
        ("note = '# type: ignore'\n", 1),
    ] {
        let context = ExecutionContext {
            file_path: Path::new("src/example.py"),
            content: source,
            ast: None,
            region_resolver: None,
        };
        let actual = generated.execute(&context);
        assert_eq!(actual, legacy.execute(&context));
        assert_eq!(actual.len(), expected);
        assert!(
            actual
                .iter()
                .all(|violation| violation.snippet == "# type: ignore")
        );
    }
    Ok(())
}

#[derive(serde::Deserialize)]
struct Definition {
    probe: Probe,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct Probe {
    file_path: Option<String>,
    positive_example: String,
    negative_example: String,
}

#[test]
fn all_builtins_match_legacy_catalog() -> Result<(), Box<dyn std::error::Error>> {
    use ratchets::rules::builtin_ast_rule_context;
    use std::fs;

    let mut regex = index_rules(load_builtin_regex_rules()?)?;
    let mut ast = index_rules(load_builtin_ast_rules()?)?;
    let context = builtin_ast_rule_context();
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut rule_count = 0;

    for row in include_str!("../docs/liquid-proto/inventory.tsv")
        .lines()
        .skip(1)
    {
        let fields: Vec<_> = row.split('\t').collect();
        let [kind, id, _, original_path] = fields.as_slice() else {
            return Err(format!("invalid inventory row: {row}").into());
        };
        if *kind == "set" {
            continue;
        }
        assert_eq!(*kind, "rule");
        rule_count += 1;
        let relative_path = original_path
            .strip_prefix("builtin-ratchets/")
            .ok_or("invalid inventory rule path")?;
        let parts: Vec<_> = relative_path.split('/').collect();
        let (feature_enabled, is_ast) = match parts.as_slice() {
            ["common", "regex", _] => (true, false),
            ["python", "regex", _] => (cfg!(feature = "lang-python"), false),
            ["python", "ast", _] => (cfg!(feature = "lang-python"), true),
            ["rust", "ast", _] => (cfg!(feature = "lang-rust"), true),
            ["typescript", "ast", _] => (cfg!(feature = "lang-typescript"), true),
            _ => return Err(format!("unexpected legacy rule path: {relative_path}").into()),
        };
        let loaded = if is_ast { &mut ast } else { &mut regex };
        let actual = loaded.remove(*id);
        assert_eq!(actual.is_some(), feature_enabled, "{id}");
        let Some(actual) = actual else {
            continue;
        };

        let legacy_source = fs::read_to_string(
            root.join("tests/fixtures/legacy-builtin")
                .join(relative_path),
        )?;
        let legacy: Box<dyn Rule> = if is_ast {
            Box::new(AstRule::from_toml_with_context(
                &legacy_source,
                Some(&context),
            )?)
        } else {
            Box::new(RegexRule::from_toml(&legacy_source)?)
        };
        assert_eq!(legacy.id(), actual.id(), "{id}");
        assert_eq!(legacy.description(), actual.description(), "{id}");
        assert_eq!(legacy.languages(), actual.languages(), "{id}");
        assert_eq!(legacy.severity(), actual.severity(), "{id}");

        let definition: Definition = serde_json::from_str(&fs::read_to_string(
            root.join("docs/liquid-proto")
                .join(id)
                .join("definition.json"),
        )?)?;
        let probe = definition.probe;
        for (content, expected_match) in [
            (&probe.positive_example, true),
            (&probe.negative_example, false),
        ] {
            let execution = ExecutionContext {
                file_path: Path::new(probe.file_path.as_deref().unwrap_or("probe.py")),
                content,
                ast: None,
                region_resolver: None,
            };
            let expected = legacy.execute(&execution);
            assert_eq!(!expected.is_empty(), expected_match, "{id}");
            assert_eq!(expected, actual.execute(&execution), "{id}");
        }
    }

    assert_eq!(rule_count, 74);
    assert!(
        ast.is_empty() && regex.is_empty(),
        "unexpected registered rules"
    );
    Ok(())
}

fn index_rules(
    rules: Vec<(ratchets::types::RuleId, Box<dyn Rule>)>,
) -> Result<std::collections::BTreeMap<String, Box<dyn Rule>>, Box<dyn std::error::Error>> {
    let mut indexed = std::collections::BTreeMap::new();
    for (id, rule) in rules {
        let key = id.as_str();
        if indexed.insert(key.to_string(), rule).is_some() {
            return Err(format!("duplicate built-in rule {key}").into());
        }
    }
    Ok(indexed)
}
