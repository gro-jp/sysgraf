# Public synthetic example: complete records use explicit constructors.
model: Project {
    version: 1
    name: {en: "Task planning", ja: "タスク計画"}
    description: {en: "A small typed model", ja: "小さな型付きモデル"}
    contexts: {tasks: {en: "Tasks", ja: "タスク"}}
    nodes: {
        plan: DomainNode {
            kind: "intent"
            name: {en: "Plan work", ja: "作業を計画する"}
            description: {en: "Organize the next task", ja: "次のタスクを整理する"}
            context: "tasks"
            intent: ""
            x: 0
            y: 0
            properties: {}
        }
        screen: DomainNode {
            kind: "view"
            name: {en: "Task screen", ja: "タスク画面"}
            description: {en: "Enter a task", ja: "タスクを入力する"}
            context: "tasks"
            intent: "plan"
            x: 280
            y: 0
            properties: {}
            sketch: UISketch {
                title: Text {en: "New task", ja: "新規タスク"}
                elements: [SketchElement {
                    id: "title"
                    kind: "field"
                    label: Text {en: "Title", ja: "件名"}
                    value: Text {en: "Review plan", ja: "計画を確認する"}
                }]
            }
        }
    }
    links: {planning_screen: DomainLink {from: "plan", to: "screen", label: {en: "uses", ja: "利用する"}}}
    scenarios: {
        planning: Scenario {
            name: {en: "Enter a task", ja: "タスクを入力する"}
            description: {en: "Start with the task screen", ja: "タスク画面から開始する"}
            intent: "plan"
            steps: {entry: ScenarioStep {node: "screen", order: 1}}
            transitions: {}
        }
    }
    behaviors: {
        title_entry: BehaviorCase {
            name: {en: "Enter a title", ja: "件名を入力する"}
            description: {en: "The screen accepts a title", ja: "画面で件名を入力できる"}
            context: "tasks"
            intent: "plan"
            nodes: ["screen"]
            scenarios: ["planning"]
            level: "acceptance"
            given: [Text {en: "The screen is open", ja: "画面が開いている"}]
            when: Text {en: "A title is entered", ja: "件名を入力する"}
            then: [Text {en: "The field shows the title", ja: "フィールドに件名が表示される"}]
        }
    }
}
