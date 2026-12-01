namespace LiquidProto.PythonNoTodoComments

/-- One modeled query occurrence, with its report site and parsed syntax facts. -/
structure Candidate where
  site : Nat
  kind : String
  containsCaseInsensitiveTodo : Bool

def qualifies (candidate : Candidate) : Bool :=
  candidate.kind == "comment" && candidate.containsCaseInsensitiveTodo

/-- Membership is at the modeled query-occurrence level. -/
def pythonNoTodoCommentsConjecture (candidates : List Candidate) (reported : List Candidate) : Prop :=
  ∀ candidate, candidate ∈ reported ↔ candidate ∈ candidates ∧ qualifies candidate = true

end LiquidProto.PythonNoTodoComments
