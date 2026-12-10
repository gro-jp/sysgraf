model: Project {
    "nodes": {
        "book": {
            "kind": "intent",
            "name": {
                "en": "Book an appointment",
                "ja": "診療を予約"
            },
            "description": {
                "en": "Find the right clinician and reserve a time.",
                "ja": "適切な医師を見つけて日時を予約する。"
            },
            "context": "scheduling",
            "intent": "book",
            "x": 30,
            "y": 130,
            "properties": {}
        },
        "appointment_api": {
            "kind": "api",
            "name": {
                "en": "Appointments API",
                "ja": "予約 API"
            },
            "description": {
                "en": "Accepts appointment requests.",
                "ja": "診療予約のリクエストを受け付ける。"
            },
            "context": "scheduling",
            "intent": "book",
            "x": 290,
            "y": 130,
            "properties": {
                "method": "POST",
                "path": "/appointments"
            }
        },
        "reserve": {
            "kind": "command",
            "name": {
                "en": "Reserve appointment",
                "ja": "予約を確保"
            },
            "description": {
                "en": "Reserve an available slot for a patient.",
                "ja": "患者のために空いている予約枠を確保する。"
            },
            "context": "scheduling",
            "intent": "book",
            "x": 550,
            "y": 130,
            "properties": {}
        },
        "appointment": {
            "kind": "aggregate",
            "name": {
                "en": "Appointment",
                "ja": "診療予約"
            },
            "description": {
                "en": "Enforces reservation and cancellation rules.",
                "ja": "予約とキャンセルの規則を適用する。"
            },
            "context": "scheduling",
            "intent": "book",
            "x": 810,
            "y": 130,
            "properties": {
                "id": "UUID",
                "patient_id": "UUID",
                "clinician_id": "UUID",
                "start": "timestamp"
            }
        },
        "reserved": {
            "kind": "event",
            "name": {
                "en": "Appointment reserved",
                "ja": "予約確定"
            },
            "description": {
                "en": "Confirms that the appointment is booked.",
                "ja": "診療予約が確定したことを通知する。"
            },
            "context": "scheduling",
            "intent": "book",
            "x": 810,
            "y": 350,
            "properties": {
                "topic": "scheduling.appointment.reserved"
            }
        },
        "notify": {
            "kind": "service",
            "name": {
                "en": "Notifications",
                "ja": "通知サービス"
            },
            "description": {
                "en": "Delivers appointment confirmations.",
                "ja": "予約確認の通知を送信する。"
            },
            "context": "scheduling",
            "intent": "book",
            "x": 550,
            "y": 350,
            "properties": {
                "channel": "email, push"
            }
        },
        "schedule": {
            "kind": "entity",
            "name": {
                "en": "Clinician schedule",
                "ja": "医師の予定"
            },
            "description": {
                "en": "Available appointment slots.",
                "ja": "予約可能な診療枠。"
            },
            "context": "scheduling",
            "intent": "book",
            "x": 290,
            "y": 350,
            "properties": {
                "clinician_id": "UUID",
                "slots": "Slot[]"
            }
        }
    },
    "links": {
        "book_appointment_api": {
            "to": "appointment_api",
            "label": {
                "en": "starts",
                "ja": "開始"
            },
            "from": "book"
        },
        "appointment_api_reserve": {
            "to": "reserve",
            "label": {
                "en": "dispatches",
                "ja": "送信"
            },
            "from": "appointment_api"
        },
        "reserve_appointment": {
            "to": "appointment",
            "label": {
                "en": "updates",
                "ja": "更新"
            },
            "from": "reserve"
        },
        "appointment_reserved": {
            "to": "reserved",
            "label": {
                "en": "publishes",
                "ja": "発行"
            },
            "from": "appointment"
        },
        "reserved_notify": {
            "to": "notify",
            "label": {
                "en": "triggers",
                "ja": "起動"
            },
            "from": "reserved"
        },
        "schedule_appointment": {
            "to": "appointment",
            "label": {
                "en": "constrains",
                "ja": "制約"
            },
            "from": "schedule"
        }
    }
}
