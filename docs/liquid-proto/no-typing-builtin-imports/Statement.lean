namespace LiquidProto.NoTypingBuiltinImports

/-- One modeled query occurrence, with its report site and parsed syntax facts. -/
structure Candidate where
  site : Nat
  isFromImport : Bool
  moduleName : String
  importedHead : String

def qualifies (candidate : Candidate) : Bool :=
  candidate.isFromImport && candidate.moduleName == "typing" &&
    (["Dict", "List", "Set", "Tuple", "Optional"].contains candidate.importedHead)

/-- Membership is at the modeled query-occurrence level. -/
def noTypingBuiltinImportsConjecture (candidates : List Candidate) (reported : List Candidate) : Prop :=
  ∀ candidate, candidate ∈ reported ↔ candidate ∈ candidates ∧ qualifies candidate = true

end LiquidProto.NoTypingBuiltinImports
