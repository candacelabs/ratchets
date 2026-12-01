namespace LiquidProto.NoBarePrint

/-- The query-relevant projection of a parsed Python node. -/
structure Node where
  isExpressionStatement : Prop
  directCallIdentifiers : List String

/-- Capture membership over parsed nodes and the legacy query predicates. -/
def conjecture (captures : Node → Prop) : Prop :=
  ∀ n, captures n ↔
    n.isExpressionStatement ∧ "print" ∈ n.directCallIdentifiers

end LiquidProto.NoBarePrint
