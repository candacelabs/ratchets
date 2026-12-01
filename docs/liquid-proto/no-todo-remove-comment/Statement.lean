namespace LiquidProto.NoTodoRemoveComment

private def utf8 (text : String) : List UInt8 :=
  text.toUTF8.data.toList

private def candidate (_before matched after : List UInt8) : Prop :=
  matched = utf8 "# TODO remove" ∧ (after = [] ∨ after.head? = some 10)

/-- On a successful scan, an eligible file produces a diagnostic exactly when
    the source has a candidate span. Match selection and locations are external. -/
def noTodoRemoveCommentConjecture
    (isPython : Bool) (source : List UInt8) (hasDiagnostic : Prop) : Prop :=
  hasDiagnostic ↔ isPython = true ∧
    ∃ before matched after : List UInt8,
      source = before ++ matched ++ after ∧
      candidate before matched after

end LiquidProto.NoTodoRemoveComment
