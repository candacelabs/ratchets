namespace LiquidProto.StaticmethodPrivateOnly

/-- One modeled query occurrence, with its report site and parsed syntax facts. -/
structure Candidate where
  site : Nat
  decoratesFunction : Bool
  decoratorIdentifier : Option String
  functionName : String

def qualifies (candidate : Candidate) : Bool :=
  candidate.decoratesFunction && candidate.decoratorIdentifier == some "staticmethod" &&
    !(candidate.functionName.startsWith "_")

/-- Membership is at the modeled query-occurrence level. -/
def staticmethodPrivateOnlyConjecture (candidates : List Candidate) (reported : List Candidate) : Prop :=
  ∀ candidate, candidate ∈ reported ↔ candidate ∈ candidates ∧ qualifies candidate = true

end LiquidProto.StaticmethodPrivateOnly
