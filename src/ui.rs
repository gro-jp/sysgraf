use axum::extract::Query;
use maud::{DOCTYPE, Markup, html};
use std::collections::HashMap;
fn t(key: &str, text: &str) -> Markup {
    html! {span data-i18n=(key) {(text)}}
}
fn button(id: &str, key: &str, text: &str) -> Markup {
    html! {button id=(id) type="button" disabled[(id == "open-source" || id == "export" || id == "fit")] {(t(key,text))}}
}
pub async fn status(Query(q): Query<HashMap<String, String>>) -> Markup {
    html! {span .status-dot {} span { (if q.get("lang").is_some_and(|x|x=="ja") {"ローカル接続済み"}else{"Local workspace connected"}) }}
}
pub async fn index() -> Markup {
    html! {
    (DOCTYPE)
    html lang="en" {
    head {meta charset="utf-8"; meta name="viewport" content="width=device-width, initial-scale=1"; meta name="theme-color" content="#f5f4ef"; meta name="htmx-config" content=r#"{"allowEval":false,"includeIndicatorStyles":false}"#;
     title {"SysGraf · Architecture, with intent"} link rel="stylesheet" href="/static/style.css"; link rel="manifest" href="/static/manifest.webmanifest"; link rel="icon" href="/static/icon.svg" type="image/svg+xml";
     script src="/static/vendor/htmx.min.js" defer {} script type="module" src="/static/app.js" {}
    }
    body {
     a .skip href="#canvas" {(t("skip","Skip to model"))}
     header .topbar {
      a .brand href="/" aria-label="SysGraf" {span .brand-mark aria-hidden="true" {"s"} "sysgraf" span .beta {(t("local","LOCAL"))}}
      div .breadcrumb {span {"◈"} span id="workspace-name" {"Care, connected"} span .crumb-separator {"/"} span {(t("architecture","Architecture"))}}
      div .top-actions {span #connection hx-get="/fragments/status" hx-trigger="load, every 30s" {"…"}
       label .sr-only for="locale" {(t("language","Language"))} select #locale disabled aria-label="Language" {option value="en" {"English"} option value="ja" {"日本語"} option value="en-ja" {"English → 日本語"} option value="ja-en" {"日本語 → English"}}
       (button("export","export","Export CUE"))
      }
     }
     main .workspace aria-busy="true" {
      aside .sidebar aria-label="Workspace navigation" data-i18n-aria="navigation" {
       div .sidebar-heading {span .eyebrow {(t("workspace","WORKSPACE"))} span .small-mono {"01"}}
       div .workspace-card {div .project-icon {"✳"} div {strong {(t("care_platform","Care platform"))} small {(t("intent_driven","Intent-driven architecture"))}}}
       label .search-box {span aria-hidden="true" {"⌕"} input #search disabled type="search" data-i18n-placeholder="search" placeholder="Find in this model…" aria-label="Find in this model" data-i18n-aria="search"; kbd {"/"}}
       nav aria-label="Bounded contexts" data-i18n-aria="contexts" {div .nav-heading {(t("contexts","BOUNDED CONTEXTS"))} div #contexts {}}
       div .nav-heading {(t("intents","INTENTS"))} div #intents {}
       div .sidebar-bottom {
        div .nav-heading {(t("source_files","SOURCE FILES"))} div #files {}
        button #new-module disabled type="button" .text-button {"+ " (t("new_module","New module"))}
        div .source-note {span .cue-badge {"CUE"} p {(t("source_truth","One model. Every perspective."))}}
       }
      }
      section .model-area {
       div .model-heading {div {div .eyebrow {(t("architecture_map","ARCHITECTURE MAP"))} h1 #context-title {"Identity & access"} p #context-description {(t("map_description","Follow the intent. Understand the system."))}} div .heading-actions {(button("open-source","source","〈 〉 CUE source")) button #open-chat .primary disabled type="button" {"✧ " (t("ask_codex","Ask Codex"))}}}
       div .model-toolbar {div .segmented role="group" aria-label="Model presentation" data-i18n-aria="presentation" {button #graph-tab .active disabled type="button" aria-pressed="true" {(t("map","Map"))} button #list-tab disabled type="button" aria-pressed="false" {(t("outline","Outline"))}} span #model-count .small-mono {} div .toolbar-spacer {} label .compact-toggle {input #show-labels type="checkbox" checked; (t("relationships","Relationships"))} (button("fit","fit","Fit to view"))}
       div #proposal-banner hidden {div {strong {(t("proposal_preview","Proposed architecture"))} span #proposal-count {}} div {(button("discard-proposal","discard","Discard")) button #apply-proposal .primary type="button" {(t("apply","Apply proposal"))}}}
       div #canvas tabindex="0" role="region" aria-label="Architecture map. Tab to nodes; use arrow keys to pan." data-i18n-aria="canvas_label" {div #graph-world {} div #empty-state hidden {(t("empty","No matching elements. Try another search or context."))} div .canvas-note {span .status-dot {} (t("canvas_hint","Explore an element to see its story"))} div .zoom-controls {(button("zoom-out","zoom_out","−"))} }
       div #outline hidden {}
       div .canvas-footer {div .legend {span .legend-item {i .principal {} (t("principal","Principal"))} span .legend-item {i .intent {} (t("intent","Intent"))} span .legend-item {i .command {} (t("command","Command"))} span .legend-item {i .event {} (t("event","Event"))} span .legend-item {i .service {} (t("service","Service"))} span .legend-item {i .aggregate {} (t("data","Data"))}} span #revision .small-mono {}}
      }
      aside #detail-panel .detail-panel aria-label="Element details" data-i18n-aria="details" {
       div .panel-title {h2 {(t("details","Element details"))} button #close-details .icon-button aria-label="Close details" data-i18n-aria="close_details" {"×"}}
       div #detail-content {div .detail-empty {span .empty-glyph {"⌘"} h3 {(t("see_connections","See how it connects"))} p {(t("select_element","Select any element to explore its role, properties, and relationships."))}}}
      }
     }
     aside #chat-panel .drawer hidden aria-label="Architecture assistant" data-i18n-aria="assistant" {
      div .panel-title {div {span .eyebrow {"CODEX"} h2 {(t("assistant","Architecture assistant"))}} button #close-chat .icon-button aria-label="Close assistant" data-i18n-aria="close_chat" {"×"}}
      div .assistant-intro {div .assistant-symbol {"✧"} h3 {(t("think_together","Think it through, together."))} p {(t("assistant_intro","Describe a change. Codex will propose a validated CUE model and redraw your architecture."))}}
      div .context-chip {span .status-dot {} span #chat-context {} }
      div #chat-messages role="log" aria-live="polite" {}
      div #suggestions {button type="button" data-prompt="webauthn" {(t("suggest_webauthn","Add passkeys to the sign-in flow"))} button type="button" data-prompt="audit" {(t("suggest_audit","Add an audit trail for authentication"))}}
      form #chat-form {label for="chat-input" {(t("your_change","What would you like to change?"))} textarea #chat-input rows="4" required maxlength="16000" data-i18n-placeholder="chat_placeholder" placeholder="Change the login flow to add WebAuthn…" {} div .chat-form-footer {small {(t("preview_first","Preview first. You decide what to keep."))} button #send-chat .primary type="submit" {(t("generate","Generate proposal"))}}}
      p .privacy-note {(t("codex_note","Uses your local Codex CLI and its authenticated model provider. The current CUE workspace is included in the request."))}
     }
     dialog #source-dialog aria-labelledby="source-title" {div .panel-title {div {span .eyebrow {(t("source_of_truth","SOURCE OF TRUTH"))} h2 id="source-title" {(t("cue_workspace","CUE workspace"))}} button #close-source .icon-button aria-label="Close source" data-i18n-aria="close_source" {"×"}}
      div .source-toolbar {label for="source-file" {(t("module","Module"))} select #source-file {} span #draft-state {}}
      label for="cue-editor" .sr-only {(t("cue_source","CUE source code"))} textarea #cue-editor spellcheck="false" autocapitalize="off" autocomplete="off" {}
      pre #validation-result role="status" aria-live="polite" {}
      div .dialog-actions {button #history type="button" {(t("history","Revision history"))} div .toolbar-spacer {} (button("validate-source","validate","Validate & preview")) button #save-source .primary type="button" {(t("save","Save module"))}}
     }
     dialog #small-dialog aria-labelledby="small-title" {form #small-form {h2 #small-title {} label #small-label for="small-input" {} input #small-input required; div #small-content {} div .dialog-actions {button #small-cancel type="button" {(t("cancel","Cancel"))} button #small-submit .primary type="submit" {(t("create","Create"))}}}}
     div #toast role="status" aria-live="polite" hidden {}
     noscript {p {"JavaScript modules are required for the interactive architecture canvas. / インタラクティブな図には JavaScript が必要です。"}}
    }
    }
    }
}
