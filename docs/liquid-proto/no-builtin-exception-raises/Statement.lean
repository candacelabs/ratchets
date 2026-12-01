namespace LiquidProto

-- The scanner returns ordered, nonoverlapping RE# matches as half-open byte spans.
-- The baseline disables multiline and dot-all matching. The pattern can override it.
-- none denotes a scan error. The projection snaps spans outward to UTF-8 boundaries.
def noBuiltinExceptionRaisesConjecture
    (scan : String → List UInt8 → Option (List (Nat × Nat)))
    (snap : List UInt8 → (Nat × Nat) → (Nat × Nat))
    (reports : String → List UInt8 → List (Nat × Nat)) : Prop :=
  ∀ (language : String) (source : List UInt8),
      reports language source =
        if language = "python" then
          ((scan "raise\\s+(ValueError|KeyError|TypeError|AttributeError|IndexError|RuntimeError|OSError|IOError)\\(" source).getD []).map (snap source)
        else []

end LiquidProto
