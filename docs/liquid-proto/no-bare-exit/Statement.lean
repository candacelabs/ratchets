namespace LiquidProto.NoBareExit

/-- The query-relevant projection of a parsed Python node. -/
structure Node where
  isCall : Prop
  functionIdentifier : Option String
  hasIntegerArgumentChild : Prop

/-- Capture membership over parsed nodes and the legacy query predicates. -/
def conjecture (captures : Node → Prop) : Prop :=
  ∀ n, captures n ↔
    n.isCall ∧ n.functionIdentifier = some "exit" ∧ n.hasIntegerArgumentChild

end LiquidProto.NoBareExit
