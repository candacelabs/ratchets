namespace LiquidProto.NoIfElifWithoutElse

/-- One modeled query occurrence, with its report site and parsed syntax facts. -/
structure Candidate where
  site : Nat
  hasConsequence : Bool
  alternativeKind : String

def qualifies (candidate : Candidate) : Bool :=
  candidate.hasConsequence && candidate.alternativeKind == "elif_clause"

/-- Membership is at the modeled query-occurrence level. -/
def noIfElifWithoutElseConjecture (candidates : List Candidate) (reported : List Candidate) : Prop :=
  ∀ candidate, candidate ∈ reported ↔ candidate ∈ candidates ∧ qualifies candidate = true

end LiquidProto.NoIfElifWithoutElse
