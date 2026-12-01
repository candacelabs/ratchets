namespace LiquidProto

def hasBareIgnoreAt (source : List Char) (offset : Nat) : Bool :=
  let suffix := source.drop offset
  let marker := "# type: ignore".toList
  suffix.take marker.length == marker &&
    (suffix.drop marker.length).head? != some '['

def bareIgnoreOffsets (source : List Char) : List Nat :=
  (List.range source.length).filter (hasBareIgnoreAt source)

def noUnlabeledTypeIgnoreConjecture : Prop :=
  ∀ (source : List Char) (offset : Nat),
    offset ∈ bareIgnoreOffsets source ↔
      offset < source.length ∧ hasBareIgnoreAt source offset = true

end LiquidProto
