namespace LiquidProto.MatchMustAssertNever

/-- The query-relevant projection of a parsed Python node. -/
structure Node where
  isMatchStatement : Prop
  text : String

/-- Capture membership over parsed nodes and the legacy query predicates. -/
def conjecture (hasWildcardAssertion : String → Prop) (captures : Node → Prop) : Prop :=
  ∀ n, captures n ↔
    n.isMatchStatement ∧ ¬ hasWildcardAssertion n.text

end LiquidProto.MatchMustAssertNever
