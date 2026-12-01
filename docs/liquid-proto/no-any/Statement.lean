namespace LiquidProto.NoAny

/-- One modeled query occurrence, with its report site and parsed syntax facts. -/
structure Candidate where
  site : Nat
  kind : String

def qualifies (candidate : Candidate) : Bool :=
  candidate.kind == "type_identifier"

/-- Membership is at the modeled query-occurrence level. -/
def noAnyConjecture (candidates : List Candidate) (reported : List Candidate) : Prop :=
  ∀ candidate, candidate ∈ reported ↔ candidate ∈ candidates ∧ qualifies candidate = true

end LiquidProto.NoAny
