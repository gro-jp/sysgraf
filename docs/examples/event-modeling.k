# Public synthetic example; no project or clinical data.
model: Project {
    "version": 1,
    "name": {
        "en": "Task lifecycle",
        "ja": "タスクのライフサイクル"
    },
    "description": {
        "en": "An event-modeling example: screen, command, event and read model.",
        "ja": "画面・コマンド・イベント・参照モデルをつなぐ例。"
    },
    "contexts": {
        "tasks": {
            "en": "Tasks",
            "ja": "タスク"
        }
    },
    "nodes": {
        "task_form": {
            "kind": "view",
            "name": {
                "en": "Task entry",
                "ja": "タスク入力"
            },
            "description": {
                "en": "Enter a task title.",
                "ja": "タスクの件名を入力する。"
            },
            "context": "tasks",
            "intent": "",
            "x": 0,
            "y": 0,
            "properties": {}
        },
        "add_task": {
            "kind": "command",
            "name": {
                "en": "Add task",
                "ja": "タスクを追加"
            },
            "description": {
                "en": "Request creation of a task.",
                "ja": "タスクの作成を要求する。"
            },
            "context": "tasks",
            "intent": "",
            "x": 300,
            "y": 220,
            "properties": {}
        },
        "task_added": {
            "kind": "event",
            "name": {
                "en": "Task added",
                "ja": "タスクが追加された"
            },
            "description": {
                "en": "A new task was recorded.",
                "ja": "新しいタスクが記録された。"
            },
            "context": "tasks",
            "intent": "",
            "x": 600,
            "y": 440,
            "properties": {}
        },
        "open_tasks": {
            "kind": "read_model",
            "name": {
                "en": "Open tasks",
                "ja": "未完了のタスク"
            },
            "description": {
                "en": "A query projection of tasks awaiting completion.",
                "ja": "完了待ちのタスクを表示する参照モデル。"
            },
            "context": "tasks",
            "intent": "",
            "x": 900,
            "y": 660,
            "properties": {
                "title": "Review proposal",
                "status": "open"
            }
        },
        "task_list": {
            "kind": "view",
            "name": {
                "en": "Task list",
                "ja": "タスク一覧"
            },
            "description": {
                "en": "Show open tasks and their completion action.",
                "ja": "未完了のタスクと完了操作を表示する。"
            },
            "context": "tasks",
            "intent": "",
            "x": 1200,
            "y": 0,
            "properties": {}
        },
        "finish_task": {
            "kind": "command",
            "name": {
                "en": "Complete task",
                "ja": "タスクを完了"
            },
            "description": {
                "en": "Request completion of the selected task.",
                "ja": "選択したタスクの完了を要求する。"
            },
            "context": "tasks",
            "intent": "",
            "x": 1500,
            "y": 220,
            "properties": {}
        },
        "task_finished": {
            "kind": "event",
            "name": {
                "en": "Task completed",
                "ja": "タスクが完了した"
            },
            "description": {
                "en": "Completion of the task was recorded.",
                "ja": "タスクの完了が記録された。"
            },
            "context": "tasks",
            "intent": "",
            "x": 1800,
            "y": 440,
            "properties": {}
        },
        "completed_tasks": {
            "kind": "read_model",
            "name": {
                "en": "Completed tasks",
                "ja": "完了したタスク"
            },
            "description": {
                "en": "A query projection of completed tasks.",
                "ja": "完了したタスクを表示する参照モデル。"
            },
            "context": "tasks",
            "intent": "",
            "x": 2100,
            "y": 660,
            "properties": {
                "title": "Review proposal",
                "status": "completed"
            }
        },
        "completion_screen": {
            "kind": "view",
            "name": {
                "en": "Completed task list",
                "ja": "完了タスク一覧"
            },
            "description": {
                "en": "Display the updated task state.",
                "ja": "更新されたタスクの状態を表示する。"
            },
            "context": "tasks",
            "intent": "",
            "x": 2400,
            "y": 0,
            "properties": {}
        }
    },
    "links": {
        "step_1": {
            "from": "task_form",
            "to": "add_task",
            "label": {
                "en": "sends",
                "ja": "送信"
            }
        },
        "step_2": {
            "from": "add_task",
            "to": "task_added",
            "label": {
                "en": "records",
                "ja": "記録"
            }
        },
        "step_3": {
            "from": "task_added",
            "to": "open_tasks",
            "label": {
                "en": "updates",
                "ja": "更新"
            }
        },
        "step_4": {
            "from": "open_tasks",
            "to": "task_list",
            "label": {
                "en": "displays",
                "ja": "表示"
            }
        },
        "step_5": {
            "from": "task_list",
            "to": "finish_task",
            "label": {
                "en": "sends",
                "ja": "送信"
            }
        },
        "step_6": {
            "from": "finish_task",
            "to": "task_finished",
            "label": {
                "en": "records",
                "ja": "記録"
            }
        },
        "step_7": {
            "from": "task_finished",
            "to": "completed_tasks",
            "label": {
                "en": "updates",
                "ja": "更新"
            }
        },
        "step_8": {
            "from": "completed_tasks",
            "to": "completion_screen",
            "label": {
                "en": "displays",
                "ja": "表示"
            }
        }
    }
}
