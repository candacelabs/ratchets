namespace LiquidProto.NoWhileTrue

/-- One modeled query occurrence, with its report site and parsed syntax facts. -/
structure Candidate where
  site : Nat
  kind : String
  conditionKind : String

def qualifies (candidate : Candidate) : Bool :=
  candidate.kind == "while_statement" && candidate.conditionKind == "true"

/-- Membership is at the modeled query-occurrence level. -/
def noWhileTrueConjecture (candidates : List Candidate) (reported : List Candidate) : Prop :=
  ∀ candidate, candidate ∈ reported ↔ candidate ∈ candidates ∧ qualifies candidate = true

end LiquidProto.NoWhileTrue
