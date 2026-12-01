namespace LiquidProto.AttrsDecorator

/-- The query-relevant projection of a parsed Python node. -/
structure Node where
  isCallDecorator : Prop
  receiver : String
  member : String
  arguments : String

private def allowedArguments : List String :=
  ["", "auto_exc=True, "].flatMap fun autoExc =>
    ["", ", frozen=True"].flatMap fun frozen =>
      ["", ", kw_only=True"].flatMap fun kwOnly =>
        ["", ", repr=False"].map fun reprFlag =>
          "(" ++ autoExc ++ "auto_attribs=True" ++ frozen ++ kwOnly ++ reprFlag ++ ")"

/-- Capture membership over parsed nodes and the legacy query predicates. -/
def conjecture (captures : Node → Prop) : Prop :=
  ∀ n, captures n ↔
    n.isCallDecorator ∧ n.receiver = "attr" ∧ n.member = "s" ∧ n.arguments ∉ allowedArguments

end LiquidProto.AttrsDecorator
