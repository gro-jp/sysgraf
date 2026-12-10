# Add alongside task-scenario.k. Public hypothetical behavior proposals.
model: Project {
    "behaviors": {
        "add_task": {
            "name": {
                "en": "Add a task",
                "ja": "タスクを追加する"
            },
            "description": {
                "en": "A proposed expectation, not an executed test.",
                "ja": "実行結果ではなく、振る舞いの提案です。"
            },
            "context": "tasks",
            "intent": "manage_tasks",
            "nodes": [
                "add",
                "added",
                "list"
            ],
            "scenarios": [
                "task_lifecycle"
            ],
            "level": "acceptance",
            "status": "proposed",
            "given": [
                {
                    "en": "The task list is empty",
                    "ja": "タスク一覧が空である"
                }
            ],
            "when": {
                "en": "The user adds “Review proposal”",
                "ja": "利用者が「提案を確認」を追加する"
            },
            "then": [
                {
                    "en": "The new task appears as pending",
                    "ja": "新しいタスクが未完了として表示される"
                }
            ]
        },
        "empty_title": {
            "name": {
                "en": "Reject an empty title",
                "ja": "空のタイトルを拒否する"
            },
            "description": {
                "en": "A proposed expectation, not an executed test.",
                "ja": "実行結果ではなく、振る舞いの提案です。"
            },
            "context": "tasks",
            "intent": "manage_tasks",
            "nodes": [
                "add"
            ],
            "scenarios": [],
            "level": "acceptance",
            "status": "proposed",
            "given": [
                {
                    "en": "The task list is empty",
                    "ja": "タスク一覧が空である"
                }
            ],
            "when": {
                "en": "The user submits an empty title",
                "ja": "利用者が空のタイトルを送信する"
            },
            "then": [
                {
                    "en": "Show a validation message and leave the list unchanged",
                    "ja": "検証メッセージを表示し、一覧は変更しない"
                }
            ]
        }
    }
}
