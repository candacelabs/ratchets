namespace LiquidProto.NoPandasImport

private def utf8 (text : String) : List UInt8 :=
  text.toUTF8.data.toList

private def leftBoundary (word : List UInt8 → Prop) (before : List UInt8) : Prop :=
  ¬ ∃ leading token, word token ∧ before = leading ++ token

private def rightBoundary (word : List UInt8 → Prop) (after : List UInt8) : Prop :=
  ¬ ∃ token trailing, word token ∧ after = token ++ trailing

private def whiteSpacePlus (whiteSpace : List UInt8 → Prop) (bytes : List UInt8) : Prop :=
  ∃ pieces : List (List UInt8), pieces ≠ [] ∧ pieces.flatten = bytes ∧
    ∀ piece ∈ pieces, whiteSpace piece

-- Class predicates stand for the corresponding RE# classes over UTF-8 byte sequences.
private def candidate (word whiteSpace : List UInt8 → Prop) (before matched after : List UInt8) : Prop :=
  leftBoundary word before ∧ rightBoundary word after ∧
    ∃ keyword gap, (keyword = "import" ∨ keyword = "from") ∧
      whiteSpacePlus whiteSpace gap ∧ matched = utf8 keyword ++ gap ++ utf8 "pandas"

/-- On a successful scan, an eligible file produces a diagnostic exactly when
    the source has a candidate span. Match selection and locations are external. -/
def noPandasImportConjecture (word whiteSpace : List UInt8 → Prop)
    (isPython : Bool) (source : List UInt8) (hasDiagnostic : Prop) : Prop :=
  hasDiagnostic ↔ isPython = true ∧
    ∃ before matched after : List UInt8,
      source = before ++ matched ++ after ∧
      candidate word whiteSpace before matched after

end LiquidProto.NoPandasImport
