namespace LiquidProto.NoTrailingComments

-- firstAtom is the RE# character class [^\s#].
private def candidate (firstAtom : List UInt8 → Prop) (_before matched _after : List UInt8) : Prop :=
  ∃ (leading body : List UInt8) (separator : UInt8),
    firstAtom leading ∧
    10 ∉ body ∧ (separator = 32 ∨ separator = 9) ∧
    matched = leading ++ body ++ [separator, 35]

/-- On a successful scan, an eligible file produces a diagnostic exactly when
    the source has a candidate span. Match selection and locations are external. -/
def noTrailingCommentsConjecture (firstAtom : List UInt8 → Prop)
    (isPython : Bool) (source : List UInt8) (hasDiagnostic : Prop) : Prop :=
  hasDiagnostic ↔ isPython = true ∧
    ∃ before matched after : List UInt8,
      source = before ++ matched ++ after ∧
      candidate firstAtom before matched after

end LiquidProto.NoTrailingComments
