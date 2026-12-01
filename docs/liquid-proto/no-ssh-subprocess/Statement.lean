namespace LiquidProto.NoSshSubprocess

private def utf8 (text : String) : List UInt8 :=
  text.toUTF8.data.toList

private def candidate (_before matched _after : List UInt8) : Prop :=
  ∃ (method : String) (left right : List UInt8),
    (method = "Popen" ∨ method = "run" ∨ method = "call" ∨
      method = "check_call" ∨ method = "check_output") ∧
    41 ∉ left ∧ 41 ∉ right ∧
    matched = utf8 "subprocess." ++ utf8 method ++ utf8 "(" ++
      left ++ utf8 "ssh" ++ right ++ utf8 ")"

/-- On a successful scan, an eligible file produces a diagnostic exactly when
    the source has a candidate span. Match selection and locations are external. -/
def noSshSubprocessConjecture
    (isPython : Bool) (source : List UInt8) (hasDiagnostic : Prop) : Prop :=
  hasDiagnostic ↔ isPython = true ∧
    ∃ before matched after : List UInt8,
      source = before ++ matched ++ after ∧
      candidate before matched after

end LiquidProto.NoSshSubprocess
