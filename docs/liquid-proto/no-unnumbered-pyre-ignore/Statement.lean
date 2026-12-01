namespace LiquidProto.NoUnnumberedPyreIgnore

private def utf8 (text : String) : List UInt8 :=
  text.toUTF8.data.toList

private def codeList (digit whiteSpace : List UInt8 → Prop) (bytes : List UInt8) : Prop :=
  ∃ pieces : List (List UInt8), pieces ≠ [] ∧ pieces.flatten = bytes ∧
    ∀ piece ∈ pieces, digit piece ∨ whiteSpace piece ∨ piece = [44]

-- Class predicates stand for the corresponding RE# classes over UTF-8 byte sequences.
private def candidate (whiteSpace digit : List UInt8 → Prop) (_before matched after : List UInt8) : Prop :=
  matched = utf8 "# pyre-ignore" ∧
    ¬ (∃ tail, after = utf8 "-all-errors" ++ tail) ∧
    ¬ (∃ codes tail, codeList digit whiteSpace codes ∧ after = [91] ++ codes ++ [93] ++ tail)

/-- On a successful scan, an eligible file produces a diagnostic exactly when
    the source has a candidate span. Match selection and locations are external. -/
def noUnnumberedPyreIgnoreConjecture (whiteSpace digit : List UInt8 → Prop)
    (isPython : Bool) (source : List UInt8) (hasDiagnostic : Prop) : Prop :=
  hasDiagnostic ↔ isPython = true ∧
    ∃ before matched after : List UInt8,
      source = before ++ matched ++ after ∧
      candidate whiteSpace digit before matched after

end LiquidProto.NoUnnumberedPyreIgnore
