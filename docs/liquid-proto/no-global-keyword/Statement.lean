namespace LiquidProto

/-- The node kind and identity of an already parsed Python syntax node. -/
structure Node where
  kind : String
  index : Nat

def captures (nodes : List Node) : List Node :=
  nodes.filter (fun node => node.kind == "global_statement")

/-- Soundness and completeness of capture membership over the node model. -/
def noGlobalKeywordConjecture : Prop :=
  ∀ (nodes : List Node) (node : Node),
    node ∈ captures nodes ↔ node ∈ nodes ∧ node.kind = "global_statement"

end LiquidProto
