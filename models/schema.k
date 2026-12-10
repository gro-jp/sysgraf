# SysGraf's app-owned contract. Source models cannot weaken this schema.
schema Text:
    en: str
    [str]: str

schema DomainNode:
    kind: "principal" | "intent" | "command" | "event" | "service" | "aggregate" | "entity" | "api" | "view" | "policy" | "read_model"
    name: Text
    description: Text
    context: str
    intent: str
    x: int | float
    y: int | float
    properties: {str:str}
    check:
        0 <= x <= 100000
        0 <= y <= 100000

schema DomainLink:
    from: str
    to: str
    label: Text

schema ScenarioStep:
    node: str
    order: int
    description: Text = {en: "", ja: ""}
    check:
        1 <= order <= 100000

schema Scenario:
    name: Text
    description: Text
    intent: str
    steps: {str:ScenarioStep}
    transitions: {str:DomainLink}

schema Project:
    version: 1
    name: Text
    description: Text
    contexts: {str:Text}
    nodes: {str:DomainNode}
    links: {str:DomainLink}
    scenarios: {str:Scenario} = {}
