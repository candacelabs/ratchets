namespace LiquidProto.NoFixmeComments

private def leftBoundary (word : List UInt8 → Prop) (before : List UInt8) : Prop :=
  ¬ ∃ leading token, word token ∧ before = leading ++ token

private def rightBoundary (word : List UInt8 → Prop) (after : List UInt8) : Prop :=
  ¬ ∃ token trailing, word token ∧ after = token ++ trailing

-- Class predicates stand for the corresponding RE# classes over UTF-8 byte sequences.
private def candidate (word : List UInt8 → Prop) (before matched after : List UInt8) : Prop :=
  leftBoundary word before ∧ rightBoundary word after ∧
    ∃ a b c d e : UInt8, matched = [a, b, c, d, e] ∧
      a ∈ [70, 102] ∧ b ∈ [73, 105] ∧ c ∈ [88, 120] ∧ d ∈ [77, 109] ∧ e ∈ [69, 101]

/-- On a successful scan, an eligible file produces a diagnostic exactly when
    the source has a candidate span. Match selection and locations are external. -/
def noFixmeCommentsConjecture (word : List UInt8 → Prop)
    (isRecognizedSource : Bool) (source : List UInt8) (hasDiagnostic : Prop) : Prop :=
  hasDiagnostic ↔ isRecognizedSource = true ∧
    ∃ before matched after : List UInt8,
      source = before ++ matched ++ after ∧
      candidate word before matched after

end LiquidProto.NoFixmeComments
