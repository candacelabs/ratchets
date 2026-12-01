namespace LiquidProto.NoTypingCast

/-- One modeled query occurrence, with its report site and parsed syntax facts. -/
structure Candidate where
  site : Nat
  isCall : Bool
  calleeKind : String
  identifierReceiver : Option String
  calleeName : String

def qualifies (candidate : Candidate) : Bool :=
  candidate.isCall && candidate.calleeName == "cast" &&
    (candidate.calleeKind == "identifier" ||
      (candidate.calleeKind == "attribute" && candidate.identifierReceiver == some "typing"))

/-- Membership is at the modeled query-occurrence level. -/
def noTypingCastConjecture (candidates : List Candidate) (reported : List Candidate) : Prop :=
  ∀ candidate, candidate ∈ reported ↔ candidate ∈ candidates ∧ qualifies candidate = true

end LiquidProto.NoTypingCast
