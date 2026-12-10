export const messages = {
  spec_kind_requirements: ["Requirements", "要件"],
  spec_kind_architecture: ["Architecture", "アーキテクチャ"],
  spec_kind_data: ["Data", "データ"],
  spec_kind_api: ["API", "API"],
  spec_kind_ui: ["UI", "UI"],
  spec_kind_events: ["Events", "イベント"],
  spec_kind_behavior_tests: ["Behavior tests", "振る舞いテスト"],
  spec_kind_open_questions: ["Open questions", "未解決の質問"],
  spec_ref_context: ["Context", "コンテキスト"],
  spec_ref_node: ["Concept", "概念"],
  spec_ref_link: ["Relationship", "関係"],
  spec_ref_scenario: ["Scenario", "シナリオ"],
  spec_ref_decision: ["Decision", "意思決定"],
  spec_ref_module: ["KCL module", "KCLモジュール"],

  specifications: ["Specifications", "仕様書"],
  project_specifications: ["Project specifications", "プロジェクトの仕様書"],
  close_specifications: ["Close specifications", "仕様書を閉じる"],
  spec_intro: ["Turn your saved model and interview decisions into traceable specifications. Review the result before relying on it.", "保存済みのモデルと対話の決定から、出典を確認できる仕様書を生成します。利用する前に内容をレビューしてください。"],
  spec_history: ["Generated specifications", "生成済みの仕様書"],
  spec_generate: ["Generate with Codex", "Codexで生成"],
  spec_empty: ["No specifications yet", "仕様書はまだありません"],
  spec_generating: ["Generating specification…", "仕様書を生成しています…"],
  spec_unreviewed: ["Unreviewed draft", "未レビューの草案"],
  spec_reviewed: ["Reviewed", "レビュー済み"],
  spec_failed: ["Generation failed", "生成に失敗しました"],
  spec_interrupted: ["Generation was interrupted. Generate again to capture the current project.", "生成が中断されました。再生成すると現在のプロジェクトを取得します。"],
  spec_drafts: ["Resolve unsaved drafts and visible proposals before generating from saved source.", "保存済みソースから生成する前に、未保存の草稿と表示中の提案を解決してください。"],
  spec_stale: ["This specification describes an earlier saved revision. Its captured evidence remains unchanged.", "この仕様書は以前の保存済みリビジョンを記述しています。保存された根拠資料は変更されません。"],
  spec_evidence: ["Captured evidence", "保存された根拠資料"],
  spec_source_record: ["Source record", "出典レコード"],
  spec_sources: ["Sources", "出典"],
  spec_more: ["Show more sections", "セクションをさらに表示"],
  spec_review: ["Mark as reviewed", "レビュー済みにする"],
  spec_download_markdown: ["Download Markdown", "Markdownをダウンロード"],
  spec_download_json: ["Download source bundle", "ソース一式をダウンロード"],
  spec_source_based: ["Source-based", "ソースに基づく"],
  spec_proposed: ["Proposed addition", "追加の提案"],
  spec_revision: ["Captured revision", "取得したリビジョン"],
  spec_loading: ["Loading specifications…", "仕様書を読み込んでいます…"],
  spec_context_limit: ["One record and its dependencies exceed the generation limit. Split the scenario or reduce its content before generating.", "一つのレコードと依存関係が生成上限を超えています。シナリオを分割するか内容を減らしてください。"],
  spec_output: ["Codex returned an invalid specification. Generate again to retry.", "Codexが無効な仕様書を返しました。再生成してお試しください。"],
  spec_reference: ["The generated specification cites missing or invalid sources.", "生成された仕様書の出典が不足しているか無効です。"],
  spec_coverage: ["The generated specification omitted required source records.", "生成された仕様書に必要な出典レコードが含まれていません。"],
  spec_source: ["The captured specification source is invalid.", "取得した仕様書のソースが無効です。"],
  spec_artifact_conflict: ["The artifact changed. Reopen it before recording review.", "生成物が変更されました。再度開いてからレビューを記録してください。"],
  spec_document: ["The specification document could not be created.", "仕様書のドキュメントを作成できませんでした。"],
  spec_id: ["Invalid specification identifier.", "仕様書の識別子が無効です。"],
  project_required: ["Open a project first.", "最初にプロジェクトを開いてください。"],

  edit_transition: ["Edit scenario transition", "シナリオの遷移を編集"],
  from_occurrence: ["From occurrence", "遷移元の出現箇所"],
  to_occurrence: ["To occurrence", "遷移先の出現箇所"],
  edit_step: ["Edit scenario step", "シナリオのステップを編集"],
  step_node: ["Step element", "ステップの要素"],
  step_order: ["Step order", "ステップの順序"],
  scenario_steps: ["Scenario occurrences", "シナリオ内の出現箇所"],
  invalid_edit_value: ["Check the field values. Step order must be a whole number from 1 to 100000.", "入力値を確認してください。ステップの順序は1〜100000の整数にしてください。"],
  edit_relationship: ["Edit relationship", "関係を編集"],
  relationship_label: ["Relationship label", "関係のラベル"],
  from_element: ["From element", "接続元の要素"],
  to_element: ["To element", "接続先の要素"],
  edit_card: ["Edit card", "カードを編集"],
  close_model_edit: ["Close editor", "編集を閉じる"],
  card_values: ["Model values", "モデルの内容"],
  property_key: ["Property key", "プロパティ名"],
  property_value: ["Property value", "プロパティ値"],
  add_property: ["Add property", "プロパティを追加"],
  duplicate_property: ["Enter a new, non-empty property key.", "未使用のプロパティ名を入力してください。"],
  review_source_changes: ["Review source changes", "ソースの変更を確認"],
  validate_model_edits: ["Validate changes", "変更を検証"],
  save_model_edits: ["Save changes", "変更を保存"],
  model_edits_ready: ["Ready to save. Review the changed source below.", "保存できます。以下のソース変更を確認してください。"],
  model_edits_saved: ["Changes saved", "変更を保存しました"],
  model_edits_empty: ["Change a value before validating.", "値を変更してから検証してください。"],
  model_edits_drafts: ["Save or discard source drafts before editing a card.", "カードを編集する前にソースの下書きを保存または破棄してください。"],
  model_edits_proposal: ["Accept or discard the current preview before editing a card.", "カードを編集する前に現在のプレビューを適用または破棄してください。"],

  scenario_changes: ["Scenarios: +{added} · ~{changed} · −{removed}", "シナリオ: +{added} ・ ~{changed} ・ −{removed}"],
  scenario: ["Scenario", "シナリオ"],
  dependency_timeline: ["Dependency flow", "依存関係の流れ"],
  scenario_timeline_help: ["Authored logical steps. Repeated cards reference the same domain concept; equal steps are parallel.", "定義された論理的な順序です。同じ概念を複数回表示でき、同じ番号のステップは並行です。"],
  scenario_elements: ["{n} occurrences · {l} transitions", "{n} ステップ ・ {l} 遷移"],
  invalid_scenario: ["Check the scenario intent, step references, order and transitions.", "シナリオの意図、ステップの参照、順序、遷移を確認してください。"],
  scope_kind: ["Change scope", "変更範囲"],
  scope_target_label: ["Focus", "対象"],
  scope_kind_project: ["Whole project", "プロジェクト全体"],
  scope_kind_context: ["Bounded context", "境界づけられたコンテキスト"],
  scope_kind_intent: ["Intent / use case", "意図・ユースケース"],
  scope_kind_node: ["Model element", "モデル要素"],
  scope_kind_module: ["Source module", "ソースモジュール"],
  scope_missing_target: ["This focus is no longer available", "この対象は現在利用できません"],
  scope_target: ["Choose an existing focus. Computed ownership may require the whole project.", "既存の対象を選択してください。所有元が動的な場合はプロジェクト全体が必要です。"],
  scope_escape: ["This change reaches outside the selected scope. Choose a wider focus or save unrelated drafts first.", "変更が選択範囲を超えています。対象を広げるか、関連しない下書きを先に保存してください。"],
  scope_loading: ["Checking included model context…", "含めるモデル情報を確認中…"],
  scope_summary: ["Editable: {editable} · Read-only: {readonly} · Omitted: {omitted}", "編集可能: {editable} ・参照のみ: {readonly} ・省略: {omitted}"],
  scope_files: ["Included and omitted modules", "含まれるモジュールと省略されるモジュール"],
  scope_editable: ["Editable source", "編集可能なソース"],
  proposal_no_changes: ["No changes proposed. Review the assistant’s explanation before trying again.", "変更の提案はありません。再試行する前にアシスタントの説明を確認してください。"],
  scope_readonly: ["Read-only context", "参照専用の情報"],
  scope_omitted: ["Source omitted from the request", "リクエストに含めないソース"],
  scope_none: ["None", "なし"],
  scope_context_note: ["The selected focus defines what Codex may change.", "選択した対象によってCodexが変更できる範囲が決まります。"],
  scope_catalog: ["A compact project reference catalog is also included.", "プロジェクトの参照用カタログも簡潔な形式で含まれます。"],
  scope_fallback: ["Dynamic KCL requires full source context. Editing permissions remain unchanged.", "動的なKCLのためソース全体を参照します。編集可能な範囲は変わりません。"],
  review_proposed_source: ["Review proposed source", "提案されたソースを確認"],
  close_proposal_source: ["Close proposal source", "提案ソースを閉じる"],
  proposal_before: ["Saved source at proposal start", "提案開始時の保存済みソース"],
  proposal_after: ["Proposed source", "提案されたソース"],
  proposal_base: ["Based on revision {revision}. Reviewing does not replace your drafts.", "基準リビジョン: {revision}。確認しても下書きは置き換わりません。"],
  delete_module: ["Mark for deletion", "削除対象にする"],
  restore_module: ["Restore module", "モジュールを復元"],
  discard_new_module: ["Discard new module", "新規モジュールを破棄"],
  validate_changes: ["Validate all changes", "全ての変更を検証"],
  changes_saved: ["Saved all changes. Architecture updated.", "全ての変更を保存し、アーキテクチャを更新しました。"],
  save_changes: ["Save all changes", "全ての変更を保存"],
  change_added: ["Added", "追加"],
  change_modified: ["Modified", "変更"],
  change_deleted: ["Deleted on save", "保存時に削除"],
  empty_changes: ["There are no pending changes.", "未保存の変更はありません。"],
  commit_uncertain: ["The complete change is visible, but disk synchronization failed. Refresh before retrying.", "変更全体は反映されましたが、ディスクへの同期に失敗しました。再試行する前に再読み込みしてください。"],
  decisions: ["Decisions", "意思決定"],
  project_decisions: ["Project decisions", "プロジェクトの意思決定"],
  close_decisions: ["Close decisions", "意思決定を閉じる"],
  decisions_intro: ["Every interview answer preserves the alternatives and actual choice as a project ADR.", "対話の各回答を、全ての選択肢と実際の決定を含むプロジェクトADRとして保持します。"],
  decisions_empty: ["Answer an interview question to create your first decision record.", "対話の質問に回答すると、最初の意思決定記録が作成されます。"],
  decided_answer: ["Your decision", "決定した回答"],
  all_alternatives: ["All alternatives and tradeoffs", "全ての選択肢とトレードオフ"],
  selected_choice: ["Selected", "選択済み"],
  decision_rationale_note: ["Option reasons were proposed by Codex. No separate user rationale was recorded.", "選択肢の理由はCodexが提案したものです。ユーザー自身の理由は別途記録されていません。"],
  behavior_seed_note: ["This decision is a traceable input for behavior specifications and tests; those still need to be formulated.", "この決定を根拠として振る舞い仕様とテストを策定できます。仕様とテストの策定は今後の作業です。"],
  open_interview: ["Open source interview", "元の対話を開く"],
  export_decisions: ["Export ADRs", "ADRをエクスポート"],
  open_project_first: ["Open a project to use this action.", "この操作にはプロジェクトを開いてください。"],
  review_model: ["Review model", "モデルを確認"],
  use_cases: ["USE CASES", "ユースケース"],
  no_use_cases: ["Your stories will appear here.", "ユーザーストーリーがここに表示されます。"],
  new_story: ["New user story", "新しいユーザーストーリー"],
  conversation_mode: ["Conversation mode", "会話モード"],
  story_mode: ["User story", "ユーザーストーリー"],
  refine_mode: ["Refine model", "モデルを改善"],
  your_story: ["What should someone be able to do?", "誰が何をできるようにしますか？"],
  your_answer: ["Your answer", "回答"],
  send_answer: ["Send answer", "回答を送信"],
  start_interview: ["Start interview", "対話を開始"],
  story_placeholder: ["As a patient, I want to book an appointment…", "患者として、診療を予約したい…"],
  interview_intro: ["Describe a user story. Codex will clarify one decision at a time, then propose a domain model.", "ユーザーストーリーを説明してください。Codexが一問ずつ確認し、ドメインモデルを提案します。"],
  interview_thinking: ["Considering your story and decisions…", "ストーリーと決定事項を検討しています…"],
  interview_question: ["Awaiting your answer", "回答待ち"],
  interview_ready: ["Ready to review", "レビュー可能"],
  interview_failed: ["Needs attention", "確認が必要"],
  interview_applied: ["Saved to project", "プロジェクトに保存済み"],
  interview_review: ["Review the proposed model, then apply it when you are ready.", "提案されたモデルを確認し、準備ができたら適用してください。"],
  interview_output: ["Codex returned an invalid interview response", "Codexの対話応答が無効です"],
  interview_conflict: ["This interview has changed. Reopen it before answering.", "対話が更新されました。開き直してから回答してください。"],
  interview_interrupted: ["The server restarted during generation. Your answers are saved; retry to continue.", "生成中にサーバーが再起動しました。回答は保存されています。再試行して続けてください。"],
  recommended: ["Recommended", "おすすめ"],
  answer_freely: ["Choose an option, or write your own answer below.", "選択肢を選ぶか、下に自由な回答を入力してください。"],
  retry_interview: ["Retry interview", "対話を再試行"],
  skip_projects: ["Skip to projects", "プロジェクトへ移動"],
  your_projects: ["Your projects", "プロジェクト"],
  project_eyebrow: ["FROM A STORY TO A SYSTEM", "ストーリーからシステムへ"],
  project_intro: ["Give your domain a home. Stories, models, decisions and specifications stay together.", "ドメインのための場所を作りましょう。ストーリー、モデル、意思決定、仕様を一つにまとめます。"],
  open_project: ["Open a project", "プロジェクトを開く"],
  create_project: ["Create project", "プロジェクトを作成"],
  project_create_hint: ["Start with a name. Your first user story comes next.", "まず名前を付けましょう。次に最初のユーザーストーリーを入力します。"],
  project_name_label: ["Project name", "プロジェクト名"],
  project_description: ["Project description", "プロジェクトの説明"],
  project_name: ["Enter a project name (1–120 characters) and a description up to 4000 characters.", "プロジェクト名は1〜120文字、説明は4000文字以内で入力してください。"],
  project_not_found: ["Project not found", "プロジェクトが見つかりません"],
  example_project: ["Explore the example domain model.", "サンプルのドメインモデルを探索できます。"],
  projects_empty: ["Create a project to begin.", "プロジェクトを作成して始めましょう。"],
  start_story: ["Start with a user story", "ユーザーストーリーから始める"],
  empty_project_intro: ["Describe who needs to do what. Build your domain model through a guided conversation.", "誰が何をする必要があるかを説明しましょう。対話を通じてドメインモデルを作成します。"],
  invalid_arguments: ["Invalid automation arguments", "自動操作の引数が無効です"],
  browser_ambiguous: ["Choose a browser tab using its client ID", "クライアントIDでブラウザーのタブを選んでください"],
  browser_busy: ["This tab has too many pending commands", "このタブには待機中の操作が多すぎます"],
  browser_error: ["The browser action failed", "ブラウザーの操作に失敗しました"],
  browser_limit: ["Too many browser tabs are connected", "接続中のブラウザータブが多すぎます"],
  browser_timeout: ["No acknowledgement received. Check the current state before retrying.", "応答を受信できませんでした。再試行する前に現在の状態を確認してください。"],
  browser_unavailable: ["Open the app in a browser to use this action", "この操作にはアプリをブラウザーで開いてください"],
  automation_action: ["Automation: {name}", "自動操作：{name}"],
  missing_translation: ["Translation not available", "翻訳がありません"],
  page_title: [
    "SysGraf · Architecture, with intent",
    "SysGraf · 意図から描くアーキテクチャ",
  ],
  local: ["LOCAL", "ローカル"],
  skip: ["Skip to model", "モデルへ移動"],
  architecture: ["Architecture", "アーキテクチャ"],
  language: ["Language", "言語"],
  tree: ["Tree", "ツリー"],
  cards: ["Cards", "カード"],
  tree_region: ["Model hierarchy by bounded context and intent", "境界づけられたコンテキストと意図によるモデル階層"],
  cards_region: ["Model cards", "モデルカード"],
  expand_all: ["Expand all", "すべて展開"],
  collapse_all: ["Collapse all", "すべて折りたたむ"],
  shared_elements: ["Shared elements", "共通の要素"],
  swimlane: ["Swimlanes", "スイムレーン"],
  swimlane_region: ["Event-modeling timeline. Element types run vertically; flow sequence runs left to right.", "イベントモデリングのタイムライン。縦軸は要素の種類、横軸は処理の順序です。"],
  timeline_start: ["Timeline start", "先頭へ"],
  type_time: ["Type / Time →", "種類 / 時間 →"],
  timeline_step: ["Step {n}", "ステップ {n}"],
  timeline_help: ["Logical flow sequence, not elapsed duration. Loops share a step and keep their return links.", "経過時間ではなく処理の順序です。ループは同じステップにまとめ、戻りの接続を表示します。"],
  lane_actors: ["People / actors", "利用者・関係者"],
  lane_ui: ["UI / screens", "UI・画面"],
  read_model: ["Read model", "参照モデル"],
  export: ["Export KCL", "KCL を書き出す"],
  navigation: ["Workspace navigation", "ワークスペースのナビゲーション"],
  workspace: ["WORKSPACE", "ワークスペース"],
  care_platform: ["Care platform", "医療プラットフォーム"],
  intent_driven: ["Intent-driven architecture", "意図を中心とした設計"],
  search: ["Find in this model…", "モデル内を検索…"],
  contexts: ["BOUNDED CONTEXTS", "境界づけられたコンテキスト"],
  intents: ["INTENTS", "意図"],
  source_files: ["SOURCE FILES", "ソースファイル"],
  new_module: ["New module", "新しいモジュール"],
  source_truth: [
    "One model. Every perspective.",
    "ひとつのモデル。すべての視点。",
  ],
  architecture_map: ["ARCHITECTURE MAP", "アーキテクチャマップ"],
  map_description: [
    "Follow the intent. Understand the system.",
    "意図をたどり、システムを理解する。",
  ],
  source: ["〈 〉 KCL source", "〈 〉 KCL ソース"],
  ask_codex: ["Ask Codex", "Codex に相談"],
  presentation: ["Model presentation", "モデルの表示形式"],
  map: ["Map", "マップ"],
  outline: ["Outline", "一覧"],
  relationships: ["Relationships", "関係"],
  fit: ["Fit to view", "全体を表示"],
  proposal_preview: ["Proposed architecture", "アーキテクチャの提案"],
  discard: ["Discard", "破棄"],
  apply: ["Apply proposal", "提案を適用"],
  canvas_label: [
    "Architecture map. Tab to nodes; use arrow keys to pan.",
    "アーキテクチャマップ。Tab で要素を選択し、矢印キーで移動します。",
  ],
  empty: [
    "No matching elements. Try another search or context.",
    "該当する要素がありません。検索条件やコンテキストを変更してください。",
  ],
  canvas_hint: [
    "Explore an element to see its story",
    "要素を選ぶと、その役割がわかります",
  ],
  zoom_out: ["Zoom out", "縮小"],
  zoom_in: ["Zoom in", "拡大"],
  principal: ["Principal", "主体"],
  intent: ["Intent", "意図"],
  command: ["Command", "コマンド"],
  event: ["Event", "イベント"],
  service: ["Service", "サービス"],
  aggregate: ["Aggregate", "集約"],
  entity: ["Entity", "エンティティ"],
  api: ["API", "API"],
  view: ["UI view", "画面"],
  policy: ["Policy", "ポリシー"],
  data: ["Data", "データ"],
  details: ["Element details", "要素の詳細"],
  close_details: ["Close details", "詳細を閉じる"],
  see_connections: ["See how it connects", "つながりを見つける"],
  select_element: [
    "Select any element to explore its role, properties, and relationships.",
    "要素を選択すると、役割、プロパティ、関係を確認できます。",
  ],
  assistant: ["Architecture assistant", "アーキテクチャアシスタント"],
  close_chat: ["Close assistant", "アシスタントを閉じる"],
  think_together: ["Think it through, together.", "一緒に、設計を深めよう。"],
  assistant_intro: [
    "Describe a change. Codex will propose a validated KCL model and redraw your architecture.",
    "変更したいことを伝えると、Codex が検証済みの KCL モデルを提案し、図を描き直します。",
  ],
  suggest_webauthn: [
    "Add passkeys to the sign-in flow",
    "ログインにパスキーを追加",
  ],
  suggest_audit: [
    "Add an audit trail for authentication",
    "認証の監査証跡を追加",
  ],
  your_change: ["What would you like to change?", "どこを変更しますか？"],
  chat_placeholder: [
    "Change the login flow to add WebAuthn…",
    "ログインフローに WebAuthn を追加して…",
  ],
  preview_first: [
    "Preview first. You decide what to keep.",
    "まずプレビュー。採用する内容はあなたが選びます。",
  ],
  generate: ["Generate proposal", "提案を生成"],
  codex_note: [
    "Uses your local Codex CLI and its authenticated model provider. Included model context is sent with your request.",
    "ローカルの Codex CLI と認証済みのモデルプロバイダーを使用します。対象のモデル情報がリクエストとともに送信されます。",
  ],
  source_of_truth: ["SOURCE OF TRUTH", "唯一の正本"],
  kcl_workspace: ["KCL workspace", "KCL ワークスペース"],
  close_source: ["Close source", "ソースを閉じる"],
  module: ["Module", "モジュール"],
  kcl_source: ["KCL source code", "KCL ソースコード"],
  history: ["Revision history", "リビジョン履歴"],
  validate: ["Validate & preview", "検証してプレビュー"],
  save: ["Save module", "モジュールを保存"],
  cancel: ["Cancel", "キャンセル"],
  create: ["Create", "作成"],
  all_contexts: ["All contexts", "すべてのコンテキスト"],
  elements: ["{n} elements · {l} links", "要素 {n} · 接続 {l}"],
  revision: ["rev {rev}", "改訂 {rev}"],
  properties: ["Properties", "プロパティ"],
  no_properties: ["No properties defined yet.", "プロパティはまだありません。"],
  context: ["Context", "コンテキスト"],
  identifier: ["Identifier", "識別子"],
  no_links: ["No relationships yet.", "関係はまだありません。"],
  outgoing: ["Outgoing", "送信先"],
  incoming: ["Incoming", "受信元"],
  edit_source: ["Edit source module", "ソースを編集"],
  focus_intent: ["Focus on this intent", "この意図に集中"],
  name: ["Name", "名前"],
  description: ["Description", "説明"],
  kind: ["Kind", "種類"],
  connected: ["Local workspace connected", "ローカル接続済み"],
  offline: [
    "Offline · viewing last saved model",
    "オフライン · 最後に保存したモデルを表示",
  ],
  loading: ["Loading workspace…", "ワークスペースを読み込み中…"],
  saved: [
    "Module saved. Architecture updated.",
    "モジュールを保存し、図を更新しました。",
  ],
  valid: [
    "KCL is valid. Preview updated.",
    "KCL は有効です。プレビューを更新しました。",
  ],
  draft: ["Unsaved draft", "未保存の下書き"],
  clean: ["Saved on disk", "保存済み"],
  readonly: ["Schema · read only", "スキーマ · 読み取り専用"],
  generating: [
    "Codex is exploring your architecture…",
    "Codex がアーキテクチャを検討中…",
  ],
  applied: [
    "Proposal applied. Your model is saved.",
    "提案を適用し、モデルを保存しました。",
  ],
  discarded: [
    "Proposal discarded. Saved model restored.",
    "提案を破棄し、保存済みモデルに戻しました。",
  ],
  proposal_changes: [
    "+{added} added · {changed} changed · −{removed} removed",
    "追加 {added} · 変更 {changed} · 削除 {removed}",
  ],
  source_preview: ["Source preview", "ソースのプレビュー"],
  source_preview_note: [
    "Validated source preview. Save the module in the KCL editor to keep this change.",
    "検証済みソースのプレビューです。変更を保持するには、KCL エディターでモジュールを保存してください。",
  ],
  export_done: [
    "Current module downloaded as KCL.",
    "現在のモジュールを KCL として保存しました。",
  ],
  module_name: [
    "Module filename (for example billing.k)",
    "モジュール名（例：billing.k）",
  ],
  module_created: [
    "New draft module created. Add your model, then validate and save.",
    "下書きモジュールを作成しました。モデルを追加し、検証して保存してください。",
  ],
  history_empty: [
    "No previous revisions yet. Saving a change creates a backup.",
    "履歴はまだありません。変更を保存するとバックアップが作成されます。",
  ],
  restore_draft: [
    "Load previous module as draft",
    "以前のモジュールを下書きとして読み込む",
  ],
  history_loaded: [
    "Previous module loaded as a draft. Validate and save to restore it.",
    "以前のモジュールを下書きとして読み込みました。復元するには検証して保存してください。",
  ],
  no_file_history: [
    "This module did not exist in that revision.",
    "そのリビジョンにはこのモジュールがありません。",
  ],
  schema_locked: [
    "The application schema is read only.",
    "アプリのスキーマは読み取り専用です。",
  ],
  offline_write: [
    "Reconnect to the local server to validate, save, or use Codex.",
    "検証、保存、Codex の利用にはローカルサーバーへの再接続が必要です。",
  ],
  failed: [
    "Something went wrong. Please try again.",
    "エラーが発生しました。もう一度お試しください。",
  ],
  network: [
    "Cannot reach the local server. Your draft is kept in this browser.",
    "ローカルサーバーに接続できません。下書きはブラウザーに保持されています。",
  ],
  invalid_kcl: [
    "KCL validation failed. The saved model has not changed.",
    "KCL の検証に失敗しました。保存済みモデルは変更されていません。",
  ],
  invalid_model: [
    "The model does not match the schema.",
    "モデルがスキーマに一致しません。",
  ],
  dangling_link: [
    "A relationship refers to an element that does not exist.",
    "存在しない要素を参照する関係があります。",
  ],
  unknown_context: [
    "An element refers to an unknown context.",
    "不明なコンテキストを参照する要素があります。",
  ],
  unknown_intent: [
    "An element refers to an unknown intent.",
    "不明な意図を参照する要素があります。",
  ],
  conflict: [
    "The workspace changed since this draft was opened. Reload the page to review the latest model; your draft is preserved.",
    "下書きを開いた後にワークスペースが変更されました。再読み込みして最新モデルを確認してください。下書きは保持されます。",
  ],
  filename: [
    "Use a filename such as billing.k; the schema is read only.",
    "billing.k のような名前を使用してください。スキーマは読み取り専用です。",
  ],
  validation_timeout: [
    "KCL validation exceeded 30 seconds.",
    "KCL の検証が30秒を超えました。",
  ],
  kcl_unavailable: [
    "KCL is not available. Check the server setup.",
    "KCL を実行できません。サーバーの設定を確認してください。",
  ],
  codex_unavailable: [
    "Codex CLI is not available. Check its installation.",
    "Codex CLI を実行できません。インストールを確認してください。",
  ],
  codex_timeout: [
    "Codex exceeded four minutes. Try a smaller change.",
    "Codex の処理が4分を超えました。変更範囲を小さくして試してください。",
  ],
  codex_failed: [
    "Codex could not complete the proposal. Check the diagnostic below.",
    "Codex は提案を完了できませんでした。以下の診断を確認してください。",
  ],
  codex_output: [
    "Codex returned an invalid response. Try again.",
    "Codex の応答が無効です。もう一度お試しください。",
  ],
  prompt_length: [
    "Enter a request of up to 16,000 characters.",
    "16,000文字以内でリクエストを入力してください。",
  ],
  context_limit: [
    "This workspace exceeds the first-build chat context limit of 2 MB.",
    "このワークスペースは初期版のチャットコンテキスト上限（2 MB）を超えています。",
  ],
  busy: [
    "Another Codex proposal is still running.",
    "別の Codex の提案を生成中です。",
  ],
  not_found: [
    "The requested item was not found.",
    "指定された項目が見つかりません。",
  ],
  not_ready: [
    "This proposal is not ready to apply.",
    "この提案はまだ適用できません。",
  ],
  io: [
    "A file operation failed. Check the server diagnostic.",
    "ファイル操作に失敗しました。サーバーの診断を確認してください。",
  ],
  pending_proposal: [
    "Review or discard the current proposal before starting another.",
    "次の提案を生成する前に、現在の提案を確認または破棄してください。",
  ],
  context_included: [
    "{file} · workspace context included",
    "{file} · ワークスペースの情報を含む",
  ],
  draft_recovered: [
    "Recovered your local draft.",
    "ローカルの下書きを復元しました。",
  ],
  no_storage: [
    "Browser storage is unavailable; drafts will only last until this page closes.",
    "ブラウザーの保存領域を利用できません。下書きはページを閉じると失われます。",
  ],
  session_lost: [
    "The server restarted and the proposal is no longer available. Generate it again.",
    "サーバーの再起動により提案が失われました。再度生成してください。",
  ],
  working: ["Working…", "処理中…"],
  module_exists: [
    "A module with that name already exists.",
    "その名前のモジュールは既に存在します。",
  ],
  preview_source: ["Review proposed KCL", "提案された KCL を確認"],
  removed_elements: ["Removed elements", "削除される要素"],
  link_changes: [
    "Links: +{added} added · {changed} changed · −{removed} removed",
    "接続：追加 {added} · 変更 {changed} · 削除 {removed}",
  ],
  new_draft: ["New module draft", "新しいモジュールの下書き"],
};
export let locale = "en";
export function setLocale(value) {
  locale = ["en", "ja", "en-ja", "ja-en"].includes(value) ? value : "en";
  document.documentElement.lang = primaryLocale();
  document.title = t("page_title");
  try {
    localStorage.setItem("sysgraf.locale", locale);
  } catch {}
}
export function languages() {
  return locale.split("-");
}
export function primaryLocale() {
  return languages()[0];
}
export function tFor(key, lang) {
  return messages[key]?.[lang === "ja" ? 1 : 0] ?? key;
}
export function localizedEntries(value) {
  const map = typeof value === "string" ? { en: value } : value;
  return languages().map((lang) => ({ lang, text: map?.[lang] ?? null }));
}
export function t(key, vars = {}) {
  let text = tFor(key, primaryLocale());
  for (const [name, value] of Object.entries(vars))
    text = text.replaceAll(`{${name}}`, String(value));
  return text;
}
export function label(value) {
  if (typeof value === "string") return value;
  if (languages().length === 1)
    return value?.[primaryLocale()] ?? value?.en ?? "";
  return (
    localizedEntries(value)
      .map((part) => part.text)
      .filter(Boolean)
      .join(" / ") ||
    value?.en ||
    ""
  );
}
export function translate(root = document) {
  for (const el of root.querySelectorAll("[data-i18n]"))
    el.textContent = t(el.dataset.i18n);
  for (const el of root.querySelectorAll("[data-i18n-placeholder]"))
    el.placeholder = t(el.dataset.i18nPlaceholder);
  for (const el of root.querySelectorAll("[data-i18n-aria]"))
    el.setAttribute("aria-label", t(el.dataset.i18nAria));
}
