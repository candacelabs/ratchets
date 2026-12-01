namespace LiquidProto.ClassmethodBuilderNaming

/-- The query-relevant projection of a parsed Python node. -/
structure Node where
  isDecoratedFunction : Prop
  decoratorIdentifiers : List String
  name : String

private def allowedPrefixes : List String :=
  ["from_", "build", "_build", "load", "get_config", "__get_pydantic_core_schema__"]

/-- Capture membership over parsed nodes and the legacy query predicates. -/
def conjecture (captures : Node → Prop) : Prop :=
  ∀ n, captures n ↔
    n.isDecoratedFunction ∧ "classmethod" ∈ n.decoratorIdentifiers ∧
    ∀ allowedPrefix ∈ allowedPrefixes, n.name.startsWith allowedPrefix = false

end LiquidProto.ClassmethodBuilderNaming
