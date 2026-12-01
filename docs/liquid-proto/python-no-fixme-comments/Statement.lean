namespace LiquidProto.PythonNoFixmeComments

/-- The query-relevant projection of a parsed Python node. -/
structure Node where
  isComment : Prop
  text : String

/-- Capture membership over parsed nodes and the legacy query predicates. -/
def conjecture (containsMarker : String → Prop) (captures : Node → Prop) : Prop :=
  ∀ n, captures n ↔
    n.isComment ∧ containsMarker n.text

end LiquidProto.PythonNoFixmeComments
