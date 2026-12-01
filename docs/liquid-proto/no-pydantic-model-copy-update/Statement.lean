namespace LiquidProto.NoPydanticModelCopyUpdate

private def utf8 (text : String) : List UInt8 :=
  text.toUTF8.data.toList

private def candidate (_before matched _after : List UInt8) : Prop :=
  ∃ body : List UInt8, 10 ∉ body ∧
    matched = utf8 ".model_copy(" ++ body ++ utf8 "update)"

/-- On a successful scan, an eligible file produces a diagnostic exactly when
    the source has a candidate span. Match selection and locations are external. -/
def noPydanticModelCopyUpdateConjecture
    (isPython : Bool) (source : List UInt8) (hasDiagnostic : Prop) : Prop :=
  hasDiagnostic ↔ isPython = true ∧
    ∃ before matched after : List UInt8,
      source = before ++ matched ++ after ∧
      candidate before matched after

end LiquidProto.NoPydanticModelCopyUpdate
