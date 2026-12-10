package architecture

#Text: {en: string, [string]: string}
#Node: {
    kind: "principal" | "intent" | "command" | "event" | "service" | "aggregate" | "entity" | "api" | "view" | "policy"
    name: #Text
    description: #Text
    context: string
    intent: string
    x: number & >=0 & <=100000
    y: number & >=0 & <=100000
    properties: {[string]: string}
}
#Link: {
    from: string
    to: string
    label: #Text
}
model: {
    version: 1
    name: #Text
    description: #Text
    contexts: {[string]: #Text}
    nodes: {[string]: #Node}
    links: {[string]: #Link}
}
