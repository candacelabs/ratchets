#![forbid(unsafe_code)]

//! Liquid Proto rule checkers and ratchet-sets embedded at compile time.

use crate::config::sets::RatchetSet;
use crate::error::RuleError;
#[cfg(any(
    feature = "lang-rust",
    feature = "lang-python",
    feature = "lang-typescript"
))]
use crate::rules::AstRule;
use crate::rules::{RegexRule, Rule, RuleContext};
use crate::types::{GlobPattern, RuleId};

/// Type alias for a list of rules with their IDs
type RuleList = Vec<(RuleId, Box<dyn Rule>)>;

/// Embedded built-in ratchet-set files.
///
/// Phase 4 of `blueprint/ratchet-sets/plan-ratchet-sets.md` ships
/// `common-starter` — the language-agnostic curated starter set. Per-language
/// starter sets (`python-starter`, `rust-starter`, `typescript-starter`) are
/// deferred to follow-up MRs so review can focus on rule curation separately.
const BUILTIN_SETS: &[(&str, &str)] = &[(
    "common-starter",
    include_str!("../../builtin-ratchets/sets/common-starter.toml"),
)];

// Each generated file exports its input to the existing production matcher.
macro_rules! checker {
    ($id:literal) => {
        ($id, {
            mod generated {
                include!(concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/docs/liquid-proto/",
                    $id,
                    "/checker.rs"
                ));
            }
            generated::RULE
        })
    };
}

/// Embedded built-in regex rule files
const BUILTIN_REGEX_RULES: &[(&str, &str)] =
    &[checker!("no-todo-comments"), checker!("no-fixme-comments")];

/// Embedded built-in regex rule files for Python
#[cfg(feature = "lang-python")]
const BUILTIN_PYTHON_REGEX_RULES: &[(&str, &str)] = &[
    checker!("no-inline-imports"),
    checker!("no-relative-imports"),
    checker!("no-import-datetime"),
    checker!("no-asyncio-import"),
    checker!("no-pandas-import"),
    checker!("no-dataclasses-import"),
    checker!("no-yaml-usage"),
    checker!("no-namedtuple-usage"),
    checker!("no-time-sleep"),
    checker!("no-click-echo"),
    checker!("no-bare-generic-types"),
    checker!("no-literal-multi-options"),
    checker!("no-init-docstrings"),
    checker!("no-args-in-docstrings"),
    checker!("no-returns-in-docstrings"),
    checker!("no-trailing-comments"),
    checker!("no-num-prefix"),
    checker!("no-builtin-exception-raises"),
    checker!("no-fstring-logging"),
    // Python regex rules: pattern-based checks
    checker!("no-pytorch-lightning"),
    checker!("no-logger-warning"),
    checker!("no-quarantine-import"),
    checker!("no-quarantine-paths"),
    checker!("no-walrus-operator"),
    checker!("no-ssh-subprocess"),
    checker!("no-os-path-join"),
    checker!("no-todo-remove-comment"),
    checker!("no-implicit-string-concat"),
    checker!("no-builtin-hash"),
    checker!("no-make-composite-seed"),
    checker!("no-numpy-default-rng"),
    checker!("no-asyncio-run"),
    checker!("no-logger-exception"),
    checker!("no-pydantic-model-copy-update"),
    checker!("no-tree-sitter-text-decode"),
    checker!("no-byte-index-source"),
    checker!("no-mypy-ignore-errors"),
    checker!("no-pyre-ignore"),
    checker!("no-pyre-fixme"),
    checker!("no-type-ignore"),
    checker!("no-unnumbered-pyre-fixme"),
    checker!("no-unnumbered-pyre-ignore"),
    checker!("no-unlabeled-type-ignore"),
];

/// Embedded built-in regex rule files for TypeScript
#[cfg(feature = "lang-typescript")]
const BUILTIN_TYPESCRIPT_REGEX_RULES: &[(&str, &str)] = &[];

/// Embedded built-in AST rule files for Rust
#[cfg(feature = "lang-rust")]
const BUILTIN_AST_RUST_RULES: &[(&str, &str)] = &[
    checker!("no-unwrap"),
    checker!("no-panic"),
    checker!("no-expect"),
    checker!("rust-no-todo-comments"),
    checker!("rust-no-fixme-comments"),
];

/// Embedded built-in AST rule files for Python
#[cfg(feature = "lang-python")]
const BUILTIN_AST_PYTHON_RULES: &[(&str, &str)] = &[
    checker!("no-bare-except"),
    checker!("no-if-elif-without-else"),
    checker!("no-inline-functions"),
    checker!("no-underscore-imports"),
    checker!("no-init-in-non-exception-classes"),
    checker!("no-base-exception"),
    checker!("no-broad-exception"),
    checker!("no-eval-usage"),
    checker!("no-exec-usage"),
    checker!("no-while-true"),
    checker!("no-global-keyword"),
    checker!("no-bare-print"),
    checker!("python-no-todo-comments"),
    checker!("python-no-fixme-comments"),
    // Python AST rules: tree-sitter query checks
    checker!("no-bare-exit"),
    checker!("no-typing-cast"),
    checker!("no-untyped-args-kwargs"),
    checker!("classmethod-builder-naming"),
    checker!("staticmethod-private-only"),
    checker!("attrs-decorator"),
    checker!("no-mutable-attr-in-frozen-dataclass"),
    checker!("match-must-assert-never"),
    checker!("no-typing-builtin-imports"),
];

/// Embedded built-in AST rule files for TypeScript
#[cfg(feature = "lang-typescript")]
const BUILTIN_AST_TYPESCRIPT_RULES: &[(&str, &str)] = &[checker!("no-any")];

/// Parse `source` as embedded regex rules and append them to `rules`. `label`
/// is interpolated into the parse-error message verbatim.
fn extend_regex_rules(
    rules: &mut RuleList,
    source: &[(&str, &str)],
    label: &str,
) -> Result<(), RuleError> {
    for (rule_name, toml_content) in source {
        let rule = RegexRule::from_toml(toml_content).map_err(|e| {
            RuleError::InvalidDefinition(format!(
                "Failed to parse built-in {} rule '{}': {}",
                label, rule_name, e
            ))
        })?;
        let rule_id = rule.id().clone();
        rules.push((rule_id, Box::new(rule) as Box<dyn Rule>));
    }
    Ok(())
}

/// Load all built-in regex rules from embedded resources
///
/// Returns a vector of tuples containing (rule_id, boxed rule).
///
/// # Errors
///
/// Returns `RuleError` if:
/// - A TOML file cannot be parsed
/// - A rule definition is invalid
pub fn load_builtin_regex_rules() -> Result<RuleList, RuleError> {
    let mut rules = Vec::new();

    extend_regex_rules(&mut rules, BUILTIN_REGEX_RULES, "regex")?;

    #[cfg(feature = "lang-python")]
    extend_regex_rules(&mut rules, BUILTIN_PYTHON_REGEX_RULES, "Python regex")?;

    #[cfg(feature = "lang-typescript")]
    extend_regex_rules(
        &mut rules,
        BUILTIN_TYPESCRIPT_REGEX_RULES,
        "TypeScript regex",
    )?;

    Ok(rules)
}

/// Parse `source` as embedded AST rules under `rule_context` and append them
/// to `rules`. `label` is interpolated into the parse-error message verbatim.
#[cfg(any(
    feature = "lang-rust",
    feature = "lang-python",
    feature = "lang-typescript"
))]
fn extend_ast_rules(
    rules: &mut RuleList,
    source: &[(&str, &str)],
    rule_context: &crate::rules::RuleContext,
    label: &str,
) -> Result<(), RuleError> {
    for (rule_name, toml_content) in source {
        let rule =
            AstRule::from_toml_with_context(toml_content, Some(rule_context)).map_err(|e| {
                RuleError::InvalidDefinition(format!(
                    "Failed to parse built-in {} rule '{}': {}",
                    label, rule_name, e
                ))
            })?;
        let rule_id = rule.id().clone();
        rules.push((rule_id, Box::new(rule) as Box<dyn Rule>));
    }
    Ok(())
}

/// Load all built-in AST rules from embedded resources
///
/// Returns a vector of tuples containing (rule_id, boxed rule).
///
/// # Errors
///
/// Returns `RuleError` if:
/// - A TOML file cannot be parsed
/// - A rule definition is invalid
/// - A tree-sitter query is invalid
pub fn load_builtin_ast_rules() -> Result<RuleList, RuleError> {
    #[cfg(any(
        feature = "lang-rust",
        feature = "lang-python",
        feature = "lang-typescript"
    ))]
    let (mut rules, rule_context) = (Vec::new(), builtin_ast_rule_context());
    #[cfg(not(any(
        feature = "lang-rust",
        feature = "lang-python",
        feature = "lang-typescript"
    )))]
    let rules = Vec::new();

    #[cfg(feature = "lang-rust")]
    extend_ast_rules(
        &mut rules,
        BUILTIN_AST_RUST_RULES,
        &rule_context,
        "Rust AST",
    )?;

    #[cfg(feature = "lang-python")]
    extend_ast_rules(
        &mut rules,
        BUILTIN_AST_PYTHON_RULES,
        &rule_context,
        "Python AST",
    )?;

    #[cfg(feature = "lang-typescript")]
    extend_ast_rules(
        &mut rules,
        BUILTIN_AST_TYPESCRIPT_RULES,
        &rule_context,
        "TypeScript AST",
    )?;

    Ok(rules)
}

/// Pattern references available to built-in AST rules.
pub fn builtin_ast_rule_context() -> RuleContext {
    RuleContext {
        patterns: [(
            "python_tests".to_string(),
            vec![
                GlobPattern::new("**/test_*.py".to_string()),
                GlobPattern::new("**/*_test.py".to_string()),
                GlobPattern::new("**/tests/**".to_string()),
            ],
        )]
        .into(),
    }
}

/// Parse `source` as embedded ratchet-sets and append them to `sets`. `label`
/// is interpolated into the parse-error message verbatim, mirroring the rule
/// extension helpers above.
fn extend_sets(
    sets: &mut Vec<RatchetSet>,
    source: &[(&str, &str)],
    label: &str,
) -> Result<(), RuleError> {
    for (set_name, toml_content) in source {
        let set = RatchetSet::from_toml(toml_content).map_err(|e| {
            RuleError::InvalidDefinition(format!(
                "Failed to parse built-in {} set '{}': {}",
                label, set_name, e
            ))
        })?;
        sets.push(set);
    }
    Ok(())
}

/// Load all built-in ratchet-sets from embedded resources.
///
/// Phase 4 of the ratchet-sets plan ships `common-starter` (cross-language
/// curated default). Per-language starter sets are deferred to follow-up
/// MRs.
///
/// # Errors
///
/// Returns [`RuleError`] if any embedded set TOML fails to parse.
pub fn load_builtin_sets() -> Result<Vec<RatchetSet>, RuleError> {
    let mut sets = Vec::new();
    extend_sets(&mut sets, BUILTIN_SETS, "embedded")?;
    Ok(sets)
}
