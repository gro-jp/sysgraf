# Public synthetic DDD example.
model: Project {
    "version": 1,
    "name": {
        "en": "Shipping handoff",
        "ja": "配送の引継ぎ"
    },
    "description": {
        "en": "An event handler requests dispatch through an external carrier.",
        "ja": "イベントハンドラーが外部配送事業者への発送を依頼する。"
    },
    "contexts": {
        "shipping": {
            "en": "Shipping",
            "ja": "配送"
        },
        "carrier": {
            "en": "Carrier integration",
            "ja": "配送事業者との連携"
        }
    },
    "nodes": {
        "deliver": {
            "kind": "intent",
            "name": {
                "en": "Deliver an order",
                "ja": "注文を配送する"
            },
            "description": {
                "en": "Arrange dispatch after an order is ready.",
                "ja": "注文の準備完了後に発送を手配する。"
            },
            "context": "shipping",
            "intent": "",
            "x": 0,
            "y": 0,
            "properties": {}
        },
        "request": {
            "kind": "command",
            "name": {
                "en": "Request shipment",
                "ja": "配送を依頼する"
            },
            "description": {
                "en": "Ask the shipping domain to arrange delivery.",
                "ja": "配送ドメインへ配達の手配を依頼する。"
            },
            "context": "shipping",
            "intent": "deliver",
            "x": 300,
            "y": 0,
            "properties": {}
        },
        "requested": {
            "kind": "event",
            "name": {
                "en": "Shipment requested",
                "ja": "配送が依頼された"
            },
            "description": {
                "en": "A recorded domain fact that the handler subscribes to.",
                "ja": "ハンドラーが購読する、記録済みのドメインの事実。"
            },
            "context": "shipping",
            "intent": "deliver",
            "x": 600,
            "y": 0,
            "properties": {}
        },
        "handler": {
            "kind": "event_handler",
            "name": {
                "en": "Arrange dispatch",
                "ja": "発送を手配する"
            },
            "description": {
                "en": "Handle Shipment requested and issue the dispatch command.",
                "ja": "配送依頼イベントを処理し、発送コマンドを発行する。"
            },
            "context": "shipping",
            "intent": "deliver",
            "x": 900,
            "y": 0,
            "properties": {}
        },
        "dispatch": {
            "kind": "command",
            "name": {
                "en": "Dispatch shipment",
                "ja": "荷物を発送する"
            },
            "description": {
                "en": "Send the delivery address to the carrier boundary.",
                "ja": "配送先住所を配送事業者との境界へ渡す。"
            },
            "context": "shipping",
            "intent": "deliver",
            "x": 1200,
            "y": 0,
            "properties": {}
        },
        "address": {
            "kind": "value_object",
            "name": {
                "en": "Delivery address",
                "ja": "配送先住所"
            },
            "description": {
                "en": "Describes the delivery destination without a separate business identity.",
                "ja": "独立した業務上の識別子を持たず、荷物の配送先を表す。"
            },
            "context": "shipping",
            "intent": "deliver",
            "x": 900,
            "y": 240,
            "properties": {}
        },
        "carrier": {
            "kind": "external_system",
            "name": {
                "en": "Carrier service",
                "ja": "配送事業者サービス"
            },
            "description": {
                "en": "An external dependency; this model does not claim control of its internals.",
                "ja": "外部依存先。その内部構造を管理しているとは主張しない。"
            },
            "context": "carrier",
            "intent": "deliver",
            "x": 1500,
            "y": 0,
            "properties": {}
        }
    },
    "links": {
        "a": {
            "from": "deliver",
            "to": "request",
            "label": {
                "en": "requires",
                "ja": "必要とする"
            }
        },
        "b": {
            "from": "request",
            "to": "requested",
            "label": {
                "en": "records",
                "ja": "記録する"
            }
        },
        "subscription": {
            "from": "requested",
            "to": "handler",
            "label": {
                "en": "is handled by",
                "ja": "処理を担当する"
            }
        },
        "c": {
            "from": "handler",
            "to": "dispatch",
            "label": {
                "en": "issues",
                "ja": "発行する"
            }
        },
        "d": {
            "from": "address",
            "to": "dispatch",
            "label": {
                "en": "supplies address",
                "ja": "住所を提供する"
            }
        },
        "e": {
            "from": "dispatch",
            "to": "carrier",
            "label": {
                "en": "requests delivery",
                "ja": "配達を依頼する"
            }
        }
    },
    "scenarios": {
        "handoff": {
            "name": {
                "en": "Event-driven carrier handoff",
                "ja": "イベントによる配送の引継ぎ"
            },
            "description": {
                "en": "Logical sequence; delivery guarantees are not assumed.",
                "ja": "論理的な順序であり、配送保証を前提としない。"
            },
            "intent": "deliver",
            "steps": {
                "request": {
                    "node": "request",
                    "order": 1
                },
                "requested": {
                    "node": "requested",
                    "order": 2
                },
                "handler": {
                    "node": "handler",
                    "order": 3
                },
                "dispatch": {
                    "node": "dispatch",
                    "order": 4
                },
                "carrier": {
                    "node": "carrier",
                    "order": 5
                }
            },
            "transitions": {
                "request_to_requested": {
                    "from": "request",
                    "to": "requested",
                    "label": {
                        "en": "Then",
                        "ja": "次へ"
                    }
                },
                "requested_to_handler": {
                    "from": "requested",
                    "to": "handler",
                    "label": {
                        "en": "Then",
                        "ja": "次へ"
                    }
                },
                "handler_to_dispatch": {
                    "from": "handler",
                    "to": "dispatch",
                    "label": {
                        "en": "Then",
                        "ja": "次へ"
                    }
                },
                "dispatch_to_carrier": {
                    "from": "dispatch",
                    "to": "carrier",
                    "label": {
                        "en": "Then",
                        "ja": "次へ"
                    }
                }
            }
        }
    }
}
