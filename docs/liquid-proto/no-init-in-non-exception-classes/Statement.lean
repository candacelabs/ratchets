namespace LiquidProto.NoInitInNonExceptionClasses

/-- One modeled query occurrence, with its report site and parsed syntax facts. -/
structure Candidate where
  site : Nat
  excludedTestPath : Bool
  directBodyFunction : Bool
  methodName : String
  className : String

def qualifies (candidate : Candidate) : Bool :=
  !candidate.excludedTestPath && candidate.directBodyFunction &&
    candidate.methodName == "__init__" &&
    !(candidate.className.endsWith "Exception") && !(candidate.className.endsWith "Error")

/-- Membership is at the modeled query-occurrence level. -/
def noInitInNonExceptionClassesConjecture (candidates : List Candidate) (reported : List Candidate) : Prop :=
  ∀ candidate, candidate ∈ reported ↔ candidate ∈ candidates ∧ qualifies candidate = true

end LiquidProto.NoInitInNonExceptionClasses
