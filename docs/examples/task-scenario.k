# Public synthetic scenario; no private project data.
model: Project {
    "version": 1,
    "name": {
        "en": "One task, one shared screen",
        "ja": "1つのタスクと共通画面"
    },
    "description": {
        "en": "Explicit scenario occurrences keep shared concepts reusable.",
        "ja": "明示的なシナリオのステップで共通の概念を再利用する。"
    },
    "contexts": {
        "tasks": {
            "en": "Tasks",
            "ja": "タスク"
        }
    },
    "nodes": {
        "manage_tasks": {
            "kind": "intent",
            "name": {
                "en": "Manage my tasks",
                "ja": "タスクを管理"
            },
            "description": {
                "en": "Add a task and mark it complete.",
                "ja": "タスクを追加して完了にする。"
            },
            "context": "tasks",
            "intent": "",
            "x": 0,
            "y": 0,
            "properties": {}
        },
        "board": {
            "kind": "view",
            "name": {
                "en": "Task board",
                "ja": "タスクボード"
            },
            "description": {
                "en": "One shared screen, shown at different points in the journey.",
                "ja": "同じ画面を流れの各時点で表示する。"
            },
            "context": "tasks",
            "intent": "manage_tasks",
            "x": 0,
            "y": 180,
            "properties": {},
            "sketch": {
                "title": {
                    "en": "My tasks",
                    "ja": "自分のタスク"
                },
                "elements": [
                    {
                        "id": "name",
                        "kind": "field",
                        "label": {
                            "en": "New task",
                            "ja": "新しいタスク"
                        },
                        "value": {
                            "en": "Review proposal",
                            "ja": "提案を確認"
                        }
                    },
                    {
                        "id": "add",
                        "kind": "action",
                        "label": {
                            "en": "Add task",
                            "ja": "追加"
                        }
                    }
                ]
            }
        },
        "add": {
            "kind": "command",
            "name": {
                "en": "Add task",
                "ja": "タスクを追加"
            },
            "description": {
                "en": "Submit a task title.",
                "ja": "タスク名を送信する。"
            },
            "context": "tasks",
            "intent": "manage_tasks",
            "x": 300,
            "y": 180,
            "properties": {}
        },
        "added": {
            "kind": "event",
            "name": {
                "en": "Task added",
                "ja": "タスクが追加された"
            },
            "description": {
                "en": "Record the accepted task.",
                "ja": "受理したタスクを記録する。"
            },
            "context": "tasks",
            "intent": "manage_tasks",
            "x": 600,
            "y": 180,
            "properties": {}
        },
        "list": {
            "kind": "read_model",
            "name": {
                "en": "Task list",
                "ja": "タスク一覧"
            },
            "description": {
                "en": "Project task events into the current list.",
                "ja": "タスクのイベントから現在の一覧を作る。"
            },
            "context": "tasks",
            "intent": "manage_tasks",
            "x": 900,
            "y": 180,
            "properties": {
                "title": "Review proposal",
                "status": "todo / done"
            }
        },
        "finish": {
            "kind": "command",
            "name": {
                "en": "Finish task",
                "ja": "タスクを完了"
            },
            "description": {
                "en": "Request completion of an existing task.",
                "ja": "既存のタスクの完了を要求する。"
            },
            "context": "tasks",
            "intent": "manage_tasks",
            "x": 300,
            "y": 450,
            "properties": {}
        },
        "finished": {
            "kind": "event",
            "name": {
                "en": "Task finished",
                "ja": "タスクが完了した"
            },
            "description": {
                "en": "Record successful completion.",
                "ja": "完了を記録する。"
            },
            "context": "tasks",
            "intent": "manage_tasks",
            "x": 600,
            "y": 450,
            "properties": {}
        }
    },
    "links": {
        "l1": {
            "from": "board",
            "to": "add",
            "label": {
                "en": "Sends",
                "ja": "送信"
            }
        },
        "l2": {
            "from": "add",
            "to": "added",
            "label": {
                "en": "Records",
                "ja": "記録"
            }
        },
        "l3": {
            "from": "added",
            "to": "list",
            "label": {
                "en": "Updates",
                "ja": "更新"
            }
        },
        "l4": {
            "from": "list",
            "to": "board",
            "label": {
                "en": "Displays",
                "ja": "表示"
            }
        },
        "l5": {
            "from": "board",
            "to": "finish",
            "label": {
                "en": "Sends",
                "ja": "送信"
            }
        },
        "l6": {
            "from": "finish",
            "to": "finished",
            "label": {
                "en": "Records",
                "ja": "記録"
            }
        },
        "l7": {
            "from": "finished",
            "to": "list",
            "label": {
                "en": "Updates",
                "ja": "更新"
            }
        },
        "l8": {
            "from": "list",
            "to": "board",
            "label": {
                "en": "Displays",
                "ja": "表示"
            }
        }
    },
    "scenarios": {
        "task_lifecycle": {
            "name": {
                "en": "Add and finish a task",
                "ja": "タスクの追加から完了まで"
            },
            "description": {
                "en": "The board appears three times; the list is projected twice.",
                "ja": "ボードを3回、一覧を2回表示する。"
            },
            "intent": "manage_tasks",
            "steps": {
                "before": {
                    "node": "board",
                    "order": 1,
                    "description": {
                        "en": "Enter “Review proposal”",
                        "ja": "「提案を確認」を入力"
                    }
                },
                "submit": {
                    "node": "add",
                    "order": 2,
                    "description": {
                        "en": "Create the task",
                        "ja": "タスクを作成"
                    }
                },
                "record": {
                    "node": "added",
                    "order": 3,
                    "description": {
                        "en": "Creation recorded",
                        "ja": "作成を記録"
                    }
                },
                "project_added": {
                    "node": "list",
                    "order": 4,
                    "description": {
                        "en": "Task is now pending",
                        "ja": "タスクは未完了"
                    }
                },
                "after_add": {
                    "node": "board",
                    "order": 5,
                    "description": {
                        "en": "Show the pending task",
                        "ja": "未完了のタスクを表示"
                    },
                    "sketch": {
                        "title": {
                            "en": "My tasks",
                            "ja": "自分のタスク"
                        },
                        "elements": [
                            {
                                "id": "todo",
                                "kind": "text",
                                "label": {
                                    "en": "To do",
                                    "ja": "未完了"
                                },
                                "value": {
                                    "en": "Review proposal",
                                    "ja": "提案を確認"
                                }
                            },
                            {
                                "id": "finish",
                                "kind": "action",
                                "label": {
                                    "en": "Finish task",
                                    "ja": "完了"
                                }
                            }
                        ]
                    }
                },
                "complete": {
                    "node": "finish",
                    "order": 6,
                    "description": {
                        "en": "Choose Finish",
                        "ja": "完了を選択"
                    }
                },
                "record_done": {
                    "node": "finished",
                    "order": 7,
                    "description": {
                        "en": "Completion recorded",
                        "ja": "完了を記録"
                    }
                },
                "project_done": {
                    "node": "list",
                    "order": 8,
                    "description": {
                        "en": "Task is now done",
                        "ja": "タスクは完了"
                    }
                },
                "after_finish": {
                    "node": "board",
                    "order": 9,
                    "description": {
                        "en": "Show the completed task",
                        "ja": "完了したタスクを表示"
                    },
                    "sketch": {
                        "title": {
                            "en": "My tasks",
                            "ja": "自分のタスク"
                        },
                        "elements": [
                            {
                                "id": "done",
                                "kind": "text",
                                "label": {
                                    "en": "Done",
                                    "ja": "完了"
                                },
                                "value": {
                                    "en": "Review proposal",
                                    "ja": "提案を確認"
                                }
                            }
                        ]
                    }
                }
            },
            "transitions": {
                "t1": {
                    "from": "before",
                    "to": "submit",
                    "label": {
                        "en": "Sends",
                        "ja": "送信"
                    }
                },
                "t2": {
                    "from": "submit",
                    "to": "record",
                    "label": {
                        "en": "Records",
                        "ja": "記録"
                    }
                },
                "t3": {
                    "from": "record",
                    "to": "project_added",
                    "label": {
                        "en": "Updates",
                        "ja": "更新"
                    }
                },
                "t4": {
                    "from": "project_added",
                    "to": "after_add",
                    "label": {
                        "en": "Displays",
                        "ja": "表示"
                    }
                },
                "t5": {
                    "from": "after_add",
                    "to": "complete",
                    "label": {
                        "en": "Sends",
                        "ja": "送信"
                    }
                },
                "t6": {
                    "from": "complete",
                    "to": "record_done",
                    "label": {
                        "en": "Records",
                        "ja": "記録"
                    }
                },
                "t7": {
                    "from": "record_done",
                    "to": "project_done",
                    "label": {
                        "en": "Updates",
                        "ja": "更新"
                    }
                },
                "t8": {
                    "from": "project_done",
                    "to": "after_finish",
                    "label": {
                        "en": "Displays",
                        "ja": "表示"
                    }
                }
            }
        }
    }
}
