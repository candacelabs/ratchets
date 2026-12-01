namespace LiquidProto.NoUntypedArgsKwargs

/-- One modeled query occurrence, with its report site and parsed syntax facts. -/
structure Candidate where
  site : Nat
  isParameter : Bool
  splatKind : String
  name : String
  annotation : Option String

def qualifies (candidate : Candidate) : Bool :=
  candidate.isParameter &&
    ((candidate.splatKind == "list_splat_pattern" && candidate.name == "args" &&
      candidate.annotation != some "P.args") ||
     (candidate.splatKind == "dictionary_splat_pattern" && candidate.name == "kwargs" &&
      candidate.annotation != some "P.kwargs"))

/-- Membership is at the modeled query-occurrence level. -/
def noUntypedArgsKwargsConjecture (candidates : List Candidate) (reported : List Candidate) : Prop :=
  ∀ candidate, candidate ∈ reported ↔ candidate ∈ candidates ∧ qualifies candidate = true

end LiquidProto.NoUntypedArgsKwargs
