namespace LiquidProto

-- Each input describes one parsed node and the query-relevant children.
-- childKind is the function child and nameKind is its field child.
def noUnwrapConjecture
    (reports : String → String → String → String → String → String → Prop)
    (glob : String → String → Prop) : Prop :=
  ∀ (language path : String) (nodeKind childKind nameKind text : String),
      reports language path nodeKind childKind nameKind text ↔
        language = "rust" ∧ ¬ glob path "**/tests/**" ∧ ¬ glob path "**/benches/**" ∧
        (nodeKind = "call_expression" ∧ childKind = "field_expression" ∧ nameKind = "field_identifier" ∧ text = "unwrap")

end LiquidProto
