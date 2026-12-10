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
    }
}
