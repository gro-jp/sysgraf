# SysGraf's app-owned contract. Source models cannot weaken this schema.
schema Text:
    en: str
    [str]: str

schema SketchElement:
    id: str
    kind: "text" | "field" | "action"
    label: Text
    value: Text = {en: "", ja: ""}
    check:
        1 <= len(id) <= 120

schema UISketch:
    title: Text
    elements: [SketchElement]
    check:
        len(elements) <= 32

schema DomainNode:
    kind: "principal" | "intent" | "command" | "event" | "service" | "aggregate" | "entity" | "api" | "view" | "policy" | "read_model" | "value_object" | "external_system" | "event_handler"
    name: Text
    description: Text
    context: str
    intent: str
    x: int | float
    y: int | float
    properties: {str:str}
    sketch?: UISketch
    check:
        0 <= x <= 100000
        0 <= y <= 100000

schema DomainLink:
    from: str
    to: str
    label: Text

schema ScenarioStep:
    sketch?: UISketch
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
