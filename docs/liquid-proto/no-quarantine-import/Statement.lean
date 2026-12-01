namespace LiquidProto.NoQuarantineImport

private def utf8 (text : String) : List UInt8 :=
  text.toUTF8.data.toList

private def whiteSpaceStar (whiteSpace : List UInt8 → Prop) (bytes : List UInt8) : Prop :=
  ∃ pieces : List (List UInt8), pieces.flatten = bytes ∧
    ∀ piece ∈ pieces, whiteSpace piece

private def whiteSpacePlus (whiteSpace : List UInt8 → Prop) (bytes : List UInt8) : Prop :=
  ∃ pieces : List (List UInt8), pieces ≠ [] ∧ pieces.flatten = bytes ∧
    ∀ piece ∈ pieces, whiteSpace piece

-- Class predicates stand for the corresponding RE# classes over UTF-8 byte sequences.
private def candidate (whiteSpace : List UInt8 → Prop) (_before matched _after : List UInt8) : Prop :=
  ∃ leading keyword gap body, whiteSpaceStar whiteSpace leading ∧
    (keyword = "from" ∨ keyword = "import") ∧ whiteSpacePlus whiteSpace gap ∧
    10 ∉ body ∧ matched = leading ++ utf8 keyword ++ gap ++ body ++ utf8 "quarantine"

/-- On a successful scan, an eligible file produces a diagnostic exactly when
    the source has a candidate span. Match selection and locations are external. -/
def noQuarantineImportConjecture (whiteSpace : List UInt8 → Prop)
    (isPython : Bool) (source : List UInt8) (hasDiagnostic : Prop) : Prop :=
  hasDiagnostic ↔ isPython = true ∧
    ∃ before matched after : List UInt8,
      source = before ++ matched ++ after ∧
      candidate whiteSpace before matched after

end LiquidProto.NoQuarantineImport
