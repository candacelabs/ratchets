namespace LiquidProto.NoInlineFunctions

/-- One modeled query occurrence, with its report site and parsed syntax facts. -/
structure Candidate where
  site : Nat
  excludedTestPath : Bool
  kind : String
  ancestorKinds : List String

def qualifies (candidate : Candidate) : Bool :=
  let boundary := candidate.ancestorKinds.find? (fun kind =>
    kind == "function_definition" || kind == "class_definition")
  !candidate.excludedTestPath && candidate.kind == "function_definition" &&
    boundary == some "function_definition"

/-- Membership is at the modeled query-occurrence level. -/
def noInlineFunctionsConjecture (candidates : List Candidate) (reported : List Candidate) : Prop :=
  ∀ candidate, candidate ∈ reported ↔ candidate ∈ candidates ∧ qualifies candidate = true

end LiquidProto.NoInlineFunctions
