model: Project {
    "nodes": {
        "patient": {
            "kind": "principal",
            "name": {
                "en": "Patient",
                "ja": "患者"
            },
            "description": {
                "en": "A person accessing their care.",
                "ja": "医療サービスを利用する人。"
            },
            "context": "identity",
            "intent": "sign_in",
            "x": 30,
            "y": 130,
            "properties": {}
        },
        "sign_in": {
            "kind": "intent",
            "name": {
                "en": "Sign in securely",
                "ja": "安全にログイン"
            },
            "description": {
                "en": "Access the patient portal with confidence.",
                "ja": "安心して患者ポータルを利用する。"
            },
            "context": "identity",
            "intent": "sign_in",
            "x": 290,
            "y": 130,
            "properties": {}
        },
        "login_api": {
            "kind": "api",
            "name": {
                "en": "Authentication API",
                "ja": "認証 API"
            },
            "description": {
                "en": "Public entry point for authentication.",
                "ja": "認証の公開エントリーポイント。"
            },
            "context": "identity",
            "intent": "sign_in",
            "x": 550,
            "y": 130,
            "properties": {
                "method": "POST",
                "path": "/auth/login"
            }
        },
        "authenticate": {
            "kind": "command",
            "name": {
                "en": "Authenticate patient",
                "ja": "患者を認証"
            },
            "description": {
                "en": "Verify credentials and establish identity.",
                "ja": "認証情報を検証し、本人確認を行う。"
            },
            "context": "identity",
            "intent": "sign_in",
            "x": 810,
            "y": 130,
            "properties": {}
        },
        "identity_service": {
            "kind": "service",
            "name": {
                "en": "Identity service",
                "ja": "認証サービス"
            },
            "description": {
                "en": "Owns credentials, sessions, and access rules.",
                "ja": "認証情報、セッション、アクセス規則を管理する。"
            },
            "context": "identity",
            "intent": "sign_in",
            "x": 810,
            "y": 350,
            "properties": {
                "boundary": "identity"
            }
        },
        "signed_in": {
            "kind": "event",
            "name": {
                "en": "Patient authenticated",
                "ja": "患者認証済み"
            },
            "description": {
                "en": "Published after successful authentication.",
                "ja": "認証成功後に発行されるイベント。"
            },
            "context": "identity",
            "intent": "sign_in",
            "x": 550,
            "y": 350,
            "properties": {
                "topic": "identity.patient.authenticated"
            }
        },
        "session": {
            "kind": "aggregate",
            "name": {
                "en": "Session",
                "ja": "セッション"
            },
            "description": {
                "en": "Maintains the authenticated session lifecycle.",
                "ja": "認証済みセッションのライフサイクルを管理する。"
            },
            "context": "identity",
            "intent": "sign_in",
            "x": 290,
            "y": 350,
            "properties": {
                "id": "UUID",
                "patient_id": "UUID",
                "expires_at": "timestamp"
            }
        },
        "portal": {
            "kind": "view",
            "name": {
                "en": "Patient portal",
                "ja": "患者ポータル"
            },
            "description": {
                "en": "A single place to manage care.",
                "ja": "医療に関する情報を一元管理する画面。"
            },
            "context": "identity",
            "intent": "sign_in",
            "x": 30,
            "y": 350,
            "properties": {}
        }
    },
    "links": {
        "patient_sign_in": {
            "to": "sign_in",
            "label": {
                "en": "wants",
                "ja": "希望"
            },
            "from": "patient"
        },
        "sign_in_login_api": {
            "to": "login_api",
            "label": {
                "en": "starts",
                "ja": "開始"
            },
            "from": "sign_in"
        },
        "login_api_authenticate": {
            "to": "authenticate",
            "label": {
                "en": "dispatches",
                "ja": "送信"
            },
            "from": "login_api"
        },
        "authenticate_identity_service": {
            "to": "identity_service",
            "label": {
                "en": "handled by",
                "ja": "処理"
            },
            "from": "authenticate"
        },
        "identity_service_signed_in": {
            "to": "signed_in",
            "label": {
                "en": "publishes",
                "ja": "発行"
            },
            "from": "identity_service"
        },
        "signed_in_session": {
            "to": "session",
            "label": {
                "en": "creates",
                "ja": "作成"
            },
            "from": "signed_in"
        },
        "session_portal": {
            "to": "portal",
            "label": {
                "en": "grants access",
                "ja": "アクセス許可"
            },
            "from": "session"
        }
    },
    "scenarios": {
        "sign_in_journey": {
            "name": {
                "en": "Sign-in journey",
                "ja": "ログインの流れ"
            },
            "description": {
                "en": "The same portal before and after authentication.",
                "ja": "認証の前後で同じポータルを表示する。"
            },
            "intent": "sign_in",
            "steps": {
                "enter": {
                    "node": "portal",
                    "order": 1,
                    "description": {
                        "en": "Enter credentials",
                        "ja": "認証情報を入力"
                    }
                },
                "submit": {
                    "node": "authenticate",
                    "order": 2,
                    "description": {
                        "en": "Request authentication",
                        "ja": "認証を要求"
                    }
                },
                "verify": {
                    "node": "identity_service",
                    "order": 3,
                    "description": {
                        "en": "Verify the identity",
                        "ja": "本人を確認"
                    }
                },
                "record": {
                    "node": "signed_in",
                    "order": 4,
                    "description": {
                        "en": "Authentication recorded",
                        "ja": "認証を記録"
                    }
                },
                "session": {
                    "node": "session",
                    "order": 5,
                    "description": {
                        "en": "Create the session",
                        "ja": "セッションを作成"
                    }
                },
                "return": {
                    "node": "portal",
                    "order": 6,
                    "description": {
                        "en": "Show the signed-in portal",
                        "ja": "ログイン済みのポータルを表示"
                    }
                }
            },
            "transitions": {
                "t1": {
                    "from": "enter",
                    "to": "submit",
                    "label": {
                        "en": "Then",
                        "ja": "次へ"
                    }
                },
                "t2": {
                    "from": "submit",
                    "to": "verify",
                    "label": {
                        "en": "Then",
                        "ja": "次へ"
                    }
                },
                "t3": {
                    "from": "verify",
                    "to": "record",
                    "label": {
                        "en": "Then",
                        "ja": "次へ"
                    }
                },
                "t4": {
                    "from": "record",
                    "to": "session",
                    "label": {
                        "en": "Then",
                        "ja": "次へ"
                    }
                },
                "t5": {
                    "from": "session",
                    "to": "return",
                    "label": {
                        "en": "Then",
                        "ja": "次へ"
                    }
                }
            }
        }
    }
}
