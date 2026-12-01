namespace LiquidProto.NoMutableAttrInFrozenDataclass

/-- One modeled query occurrence, with its report site and parsed syntax facts. -/
structure Candidate where
  site : Nat
  decoratorObject : String
  decoratorAttribute : String
  arguments : String
  directBodyAssignment : Bool
  identifierTarget : Bool
  annotationLeadingWord : Option String

def qualifies (candidate : Candidate) : Bool :=
  candidate.decoratorObject == "attr" && candidate.decoratorAttribute == "s" &&
    ((candidate.arguments.splitOn "auto_attribs=True").length > 1) &&
    ((candidate.arguments.splitOn "frozen=True").length > 1) &&
    candidate.directBodyAssignment && candidate.identifierTarget &&
    (candidate.annotationLeadingWord == some "Dict" ||
      candidate.annotationLeadingWord == some "List" ||
      candidate.annotationLeadingWord == some "Set")

/-- Membership is at the modeled query-occurrence level. -/
def noMutableAttrInFrozenDataclassConjecture (candidates : List Candidate) (reported : List Candidate) : Prop :=
  ∀ candidate, candidate ∈ reported ↔ candidate ∈ candidates ∧ qualifies candidate = true

end LiquidProto.NoMutableAttrInFrozenDataclass
