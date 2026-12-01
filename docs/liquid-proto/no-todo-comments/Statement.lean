namespace LiquidProto.NoTodoComments

private def leftBoundary (word : List UInt8 → Prop) (before : List UInt8) : Prop :=
  ¬ ∃ leading token, word token ∧ before = leading ++ token

private def rightBoundary (word : List UInt8 → Prop) (after : List UInt8) : Prop :=
  ¬ ∃ token trailing, word token ∧ after = token ++ trailing

-- Class predicates stand for the corresponding RE# classes over UTF-8 byte sequences.
private def candidate (word : List UInt8 → Prop) (before matched after : List UInt8) : Prop :=
  leftBoundary word before ∧ rightBoundary word after ∧
    ∃ a b c d : UInt8, matched = [a, b, c, d] ∧
      a ∈ [84, 116] ∧ b ∈ [79, 111] ∧ c ∈ [68, 100] ∧ d ∈ [79, 111]

/-- On a successful scan, an eligible file produces a diagnostic exactly when
    the source has a candidate span. Match selection and locations are external. -/
def noTodoCommentsConjecture (word : List UInt8 → Prop)
    (isRecognizedSource : Bool) (source : List UInt8) (hasDiagnostic : Prop) : Prop :=
  hasDiagnostic ↔ isRecognizedSource = true ∧
    ∃ before matched after : List UInt8,
      source = before ++ matched ++ after ∧
      candidate word before matched after

end LiquidProto.NoTodoComments
