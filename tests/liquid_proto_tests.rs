#![forbid(unsafe_code)]
#![cfg(feature = "lang-python")]

use ratchets::rules::{AstRule, ExecutionContext, Rule, load_builtin_ast_rules};
use std::path::Path;

#[test]
fn generated_checker_matches_legacy_rule() -> Result<(), Box<dyn std::error::Error>> {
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
