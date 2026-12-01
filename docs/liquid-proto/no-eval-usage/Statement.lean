namespace LiquidProto.NoEvalUsage

/-- The query-relevant projection of a parsed Python node. -/
structure Node where
  isCall : Prop
  functionIdentifier : Option String

/-- Capture membership over parsed nodes and the legacy query predicates. -/
def conjecture (captures : Node → Prop) : Prop :=
  ∀ n, captures n ↔
    n.isCall ∧ n.functionIdentifier = some "eval"

end LiquidProto.NoEvalUsage
