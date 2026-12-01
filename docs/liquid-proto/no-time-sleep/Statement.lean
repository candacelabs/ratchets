namespace LiquidProto.NoTimeSleep

private def utf8 (text : String) : List UInt8 :=
  text.toUTF8.data.toList

private def leftBoundary (word : List UInt8 → Prop) (before : List UInt8) : Prop :=
  ¬ ∃ leading token, word token ∧ before = leading ++ token

private def rightBoundary (word : List UInt8 → Prop) (after : List UInt8) : Prop :=
  ¬ ∃ token trailing, word token ∧ after = token ++ trailing

private def whiteSpaceStar (whiteSpace : List UInt8 → Prop) (bytes : List UInt8) : Prop :=
  ∃ pieces : List (List UInt8), pieces.flatten = bytes ∧
    ∀ piece ∈ pieces, whiteSpace piece

private def whiteSpacePlus (whiteSpace : List UInt8 → Prop) (bytes : List UInt8) : Prop :=
  ∃ pieces : List (List UInt8), pieces ≠ [] ∧ pieces.flatten = bytes ∧
    ∀ piece ∈ pieces, whiteSpace piece

-- Class predicates stand for the corresponding RE# classes over UTF-8 byte sequences.
private def candidate (word whiteSpace : List UInt8 → Prop) (before matched after : List UInt8) : Prop :=
  leftBoundary word before ∧
    ((∃ gap, whiteSpaceStar whiteSpace gap ∧ matched = utf8 "time.sleep" ++ gap ++ utf8 "(") ∨
     (rightBoundary word after ∧ ∃ a b c,
       whiteSpacePlus whiteSpace a ∧ whiteSpacePlus whiteSpace b ∧ whiteSpacePlus whiteSpace c ∧
       matched = utf8 "from" ++ a ++ utf8 "time" ++ b ++ utf8 "import" ++ c ++ utf8 "sleep"))

/-- On a successful scan, an eligible file produces a diagnostic exactly when
    the source has a candidate span. Match selection and locations are external. -/
def noTimeSleepConjecture (word whiteSpace : List UInt8 → Prop)
    (isPython : Bool) (source : List UInt8) (hasDiagnostic : Prop) : Prop :=
  hasDiagnostic ↔ isPython = true ∧
    ∃ before matched after : List UInt8,
      source = before ++ matched ++ after ∧
      candidate word whiteSpace before matched after

end LiquidProto.NoTimeSleep
