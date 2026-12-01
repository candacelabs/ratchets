namespace LiquidProto.NoReturnsInDocstrings

private def utf8 (text : String) : List UInt8 :=
  text.toUTF8.data.toList

private def candidate (_before matched _after : List UInt8) : Prop :=
  ∃ body : List UInt8, body.length ≤ 500 ∧
    matched = utf8 "\"\"\"" ++ body ++ utf8 "Returns:"

/-- On a successful scan, an eligible file produces a diagnostic exactly when
    the source has a candidate span. Match selection and locations are external. -/
def noReturnsInDocstringsConjecture
    (isPython : Bool) (source : List UInt8) (hasDiagnostic : Prop) : Prop :=
  hasDiagnostic ↔ isPython = true ∧
    ∃ before matched after : List UInt8,
      source = before ++ matched ++ after ∧
      candidate before matched after

end LiquidProto.NoReturnsInDocstrings
