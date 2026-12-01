namespace LiquidProto

-- Each input describes one parsed node and the query-relevant children.
def rustNoFixmeCommentsConjecture
    (reports : String → String → String → String → Prop)
    (containsIgnoreCase : String × String → Prop) : Prop :=
  ∀ (language path : String) (nodeKind text : String),
      reports language path nodeKind text ↔
        language = "rust" ∧
        ((nodeKind = "line_comment" ∨ nodeKind = "block_comment") ∧ containsIgnoreCase (text, "FIXME"))

end LiquidProto
