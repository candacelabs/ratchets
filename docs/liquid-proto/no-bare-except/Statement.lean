namespace LiquidProto.NoBareExcept

/-- The query-relevant projection of a parsed Python node. -/
structure Node where
  isExceptClause : Prop
  hasBlockChild : Prop

/-- Capture membership over parsed nodes and the legacy query predicates. -/
def conjecture (captures : Node → Prop) : Prop :=
  ∀ n, captures n ↔
    n.isExceptClause ∧ n.hasBlockChild

end LiquidProto.NoBareExcept
