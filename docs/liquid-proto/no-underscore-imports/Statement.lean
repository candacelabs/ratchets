namespace LiquidProto.NoUnderscoreImports

/-- One modeled query occurrence, with its report site and parsed syntax facts. -/
structure Candidate where
  site : Nat
  excludedTestPath : Bool
  isImportedName : Bool
  importedHead : String

def qualifies (candidate : Candidate) : Bool :=
  !candidate.excludedTestPath && candidate.isImportedName && candidate.importedHead.startsWith "_"

/-- Membership is at the modeled query-occurrence level. -/
def noUnderscoreImportsConjecture (candidates : List Candidate) (reported : List Candidate) : Prop :=
  ∀ candidate, candidate ∈ reported ↔ candidate ∈ candidates ∧ qualifies candidate = true

end LiquidProto.NoUnderscoreImports
