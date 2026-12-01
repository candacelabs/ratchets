namespace LiquidProto.NoBaseException

/-- The query-relevant projection of a parsed Python node. -/
structure Node where
  isExceptClause : Prop
  directIdentifiers : List String
  asPatternIdentifiers : List String

/-- Capture membership over parsed nodes and the legacy query predicates. -/
def conjecture (captures : Node → Prop) : Prop :=
  ∀ n, captures n ↔
    n.isExceptClause ∧ ("BaseException" ∈ n.directIdentifiers ∨ "BaseException" ∈ n.asPatternIdentifiers)

end LiquidProto.NoBaseException
