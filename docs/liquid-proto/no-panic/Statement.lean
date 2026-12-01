namespace LiquidProto

-- Each input describes one parsed node and the query-relevant children.
-- childKind is the macro child.
def noPanicConjecture
    (reports : String → String → String → String → String → Prop)
    (glob : String → String → Prop) : Prop :=
  ∀ (language path : String) (nodeKind childKind text : String),
      reports language path nodeKind childKind text ↔
        language = "rust" ∧ ¬ glob path "**/tests/**" ∧ ¬ glob path "**/benches/**" ∧
        (nodeKind = "macro_invocation" ∧ childKind = "identifier" ∧ text = "panic")

end LiquidProto
