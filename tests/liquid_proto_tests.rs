#![forbid(unsafe_code)]
#![cfg(feature = "lang-python")]

use ratchets::rules::{
    AstRule, ExecutionContext, RegexRule, Rule, load_builtin_ast_rules, load_builtin_regex_rules,
};
use std::path::Path;

#[path = "../docs/liquid-proto/no-unlabeled-type-ignore/checker.rs"]
mod no_unlabeled_type_ignore;

#[test]
fn generated_ast_checker_matches_legacy_rule() -> Result<(), Box<dyn std::error::Error>> {
    let legacy = AstRule::from_toml(include_str!(
        "../docs/liquid-proto/no-global-keyword/legacy.toml"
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

#[test]
fn generated_regex_checker_matches_legacy_rule() -> Result<(), Box<dyn std::error::Error>> {
    let legacy_source =
        include_str!("../builtin-ratchets/python/regex/no-unlabeled-type-ignore.toml");
    let generated_source = no_unlabeled_type_ignore::RULE;
    assert_eq!(
        toml::from_str::<toml::Value>(generated_source)?,
        toml::from_str::<toml::Value>(legacy_source)?
    );
    let generated = RegexRule::from_toml(generated_source)?;
    let legacy = load_builtin_regex_rules()?
        .into_iter()
        .find(|(id, _)| id.as_str() == "no-unlabeled-type-ignore")
        .ok_or("missing legacy built-in rule")?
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
