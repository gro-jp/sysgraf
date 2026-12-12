use axum::extract::Query;
use maud::{DOCTYPE, Markup, html};
use std::collections::HashMap;
fn t(key: &str, text: &str) -> Markup {
    html! {span data-i18n=(key) {(text)}}
}
fn button(id: &str, key: &str, text: &str) -> Markup {
    html! {button id=(id) type="button" disabled[(id == "open-source" || id == "export" || id == "fit")] {(t(key,text))}}
}
fn preferences_dialog() -> Markup {
    html! {
        dialog #preferences-dialog aria-labelledby="preferences-title" {
            div .panel-title { h2 #preferences-title {(t("preferences","Preferences"))} button #close-preferences .icon-button type="button" aria-label="Close preferences" data-i18n-aria="preferences_close" {"×"} }
            p {(t("preferences_intro","Choose the local CLI used for new assistant sessions. Each discussion can use a different engine."))}
            form #preferences-form {
                label for="preferred-engine" {(t("preferred_engine","Preferred assistant CLI"))}
                select #preferred-engine required {}
                p {(t("preferences_local","Uses your locally installed, authenticated CLI. Changing this preference does not change its account or settings."))}
                button #save-preferences .primary type="submit" {(t("preferences_save","Save preferences"))}
            }
            p #preferences-status role="status" aria-live="polite" {}
        }
    }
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
     a .skip href="#canvas" id="skip-model" {(t("skip","Skip to model"))}
     header .topbar {
      a .brand href="/" aria-label="SysGraf" {span .brand-mark aria-hidden="true" {"s"} "sysgraf" span .beta {(t("local","LOCAL"))}}
      div .breadcrumb {span {"◈"} span id="workspace-name" {"Care, connected"} span .crumb-separator {"/"} span {(t("architecture","Architecture"))}}
      div .top-actions {span #connection hx-get="/fragments/status" hx-trigger="load, every 30s" {"…"}
       label .sr-only for="locale" {(t("language","Language"))} select #locale disabled aria-label="Language" {option value="en" {"English"} option value="ja" {"日本語"} option value="en-ja" {"English → 日本語"} option value="ja-en" {"日本語 → English"}}
       (button("open-preferences","preferences","Preferences"))
       (button("export","export","Export KCL"))
      }
     }
     main .workspace aria-busy="true" {
      aside .sidebar aria-label="Workspace navigation" data-i18n-aria="navigation" {
       div .sidebar-heading {span .eyebrow {(t("workspace","WORKSPACE"))} span .small-mono {"01"}}
       div .workspace-card {div .project-icon {"✳"} div {strong #project-name-label {"…"} small {(t("intent_driven","Intent-driven architecture"))}}}
       label .search-box {span aria-hidden="true" {"⌕"} input #search disabled type="search" data-i18n-placeholder="search" placeholder="Find in this model…" aria-label="Find in this model" data-i18n-aria="search"; kbd {"/"}}
       nav aria-label="Bounded contexts" data-i18n-aria="contexts" {div .nav-heading {(t("contexts","BOUNDED CONTEXTS"))} div #contexts {}}
       div .nav-heading {(t("use_cases","USE CASES"))} div #use-cases tabindex="0" {} button #new-story disabled type="button" .text-button {"+ " (t("new_story","New user story"))}
       div .nav-heading {(t("intents","INTENTS"))} div #intents {}
       div .sidebar-bottom {
        div .nav-heading {(t("source_files","SOURCE FILES"))} div #files {}
        button #new-module disabled type="button" .text-button {"+ " (t("new_module","New module"))}
        div .source-note {span .k-badge {"KCL"} p {(t("source_truth","One model. Every perspective."))}}
       }
      }
      section .model-area {
       div .model-heading {div {div .eyebrow {(t("architecture_map","ARCHITECTURE MAP"))} h1 #context-title {"Identity & access"} p #context-description {(t("map_description","Follow the intent. Understand the system."))}} div .heading-actions {button #add-concept disabled type="button" {(t("add_concept","Add concept"))} button #open-generations disabled type="button" {(t("generations","Code"))} button #open-specifications disabled type="button" {(t("specifications","Specifications"))} button #open-decisions disabled type="button" {(t("decisions","Decisions"))} (button("open-source","source","〈 〉 KCL source")) button #open-chat .primary disabled type="button" {"✧ " (t("ask_codex","Ask assistant"))}}}
       div .model-toolbar {div .segmented role="group" aria-label="Model presentation" data-i18n-aria="presentation" {button #graph-tab .active disabled type="button" aria-pressed="true" {(t("map","Map"))} button #list-tab disabled type="button" aria-pressed="false" {(t("outline","Outline"))} button #swimlane-tab disabled type="button" aria-pressed="false" {(t("swimlane","Swimlanes"))} button #tree-tab disabled type="button" aria-pressed="false" {(t("tree","Tree"))} button #cards-tab disabled type="button" aria-pressed="false" {(t("cards","Cards"))}} span #model-count .small-mono {} div .toolbar-spacer {} label .compact-toggle {input #show-labels type="checkbox" checked; (t("relationships","Relationships"))} (button("fit","fit","Fit to view"))}
       p #offline-status .cache-warning hidden role="status" {(t("offline","Offline · viewing last saved model"))}
       p #offline-cache-warning .cache-warning hidden role="status" {(t("offline_cache_failed","This model could not be cached for offline use. Your saved server files are unchanged."))}
       div #scenario-controls hidden {label for="scenario" {(t("scenario","Scenario"))} select #scenario disabled {} button #scenario-search-toggle type="button" disabled aria-label="Find a scenario" data-i18n-aria="scenario_find" aria-expanded="false" aria-controls="scenario-search-panel" {svg viewBox="0 0 24 24" aria-hidden="true" {circle cx="10" cy="10" r="6" {} path d="M15 15l6 6" {}}} button #scenario-add-step type="button" disabled {(t("add_step","Add scenario step"))} p #scenario-help {} div #scenario-search-panel hidden {label .sr-only for="scenario-search" {(t("scenario_find","Find a scenario"))} input #scenario-search type="search" autocomplete="off" aria-controls="scenario" aria-describedby="scenario-search-status" placeholder="ID, name, use case or context" data-i18n-placeholder="scenario_search_hint"; button #scenario-search-clear type="button" {(t("scenario_search_clear","Clear"))} p #scenario-search-status role="status" {}}}
       div #proposal-banner hidden {div {strong {(t("proposal_preview","Proposed architecture"))} span #proposal-count {}} div {(button("discard-proposal","discard","Discard")) button #apply-proposal .primary type="button" {(t("apply","Apply proposal"))}}}
       div #canvas tabindex="0" role="region" aria-label="Architecture map. Tab to nodes; use arrow keys to pan." data-i18n-aria="canvas_label" {div #empty-project hidden {span .project-glyph aria-hidden="true" {"✧"} h2 {(t("start_story","Start with a user story"))} p {(t("empty_project_intro","Describe who needs to do what. Build your domain model through a guided conversation."))} button #start-story .primary disabled type="button" {(t("start_story","Start with a user story"))}} div #graph-world {} div #empty-state hidden {(t("empty","No matching elements. Try another search or context."))} div .canvas-note {span .status-dot {} (t("canvas_hint","Explore an element to see its story"))} div .zoom-controls {(button("zoom-out","zoom_out","−"))} }
       div #outline hidden tabindex="0" {}
       div #swimlanes hidden tabindex="0" role="region" aria-label="Event-modeling timeline" data-i18n-aria="swimlane_region" {}
       div #tree-controls hidden {button #tree-expand type="button" {(t("expand_all","Expand all"))} button #tree-collapse type="button" {(t("collapse_all","Collapse all"))}}
       div #tree hidden tabindex="0" role="region" aria-label="Model hierarchy" data-i18n-aria="tree_region" {}
       div #cards hidden tabindex="0" role="region" aria-label="Model cards" data-i18n-aria="cards_region" {}
       div .canvas-footer {div #model-legend .legend hidden role="list" aria-label="Visible element types" data-i18n-aria="visible_types" {} span #revision .small-mono {}}
      }
      aside #detail-panel .detail-panel aria-label="Element details" data-i18n-aria="details" {
       div .panel-title {h2 {(t("details","Element details"))} button #close-details .icon-button aria-label="Close details" data-i18n-aria="close_details" {"×"}}
       div #detail-content {div .detail-empty {span .empty-glyph {"⌘"} h3 {(t("see_connections","See how it connects"))} p {(t("select_element","Select any element to explore its role, properties, and relationships."))}}}
      }
     }
     aside #chat-panel .drawer hidden aria-label="Architecture assistant" data-i18n-aria="assistant" {
      div .panel-title {div {span #assistant-engine-name .eyebrow {"Codex CLI"} h2 {(t("assistant","Architecture assistant"))}} button #close-chat .icon-button aria-label="Close assistant" data-i18n-aria="close_chat" {"×"}}
      div .assistant-engine-control {label for="assistant-engine" {(t("assistant_engine","CLI for this discussion"))} select #assistant-engine aria-describedby="assistant-engine-note" {} small #assistant-engine-note role="status" aria-live="polite" {} }
      div .context-chip {span .status-dot {} span #chat-context {} }
      div .assistant-body {
      div .assistant-intro {div .assistant-symbol {"✧"} h3 #assistant-scope-title {(t("think_together","Think it through, together."))} p #assistant-scope-description {(t("assistant_intro","Describe a change. Your assistant will propose a validated KCL model and redraw your architecture."))}}
      div .chat-mode role="group" aria-label="Conversation mode" data-i18n-aria="conversation_mode" {button #story-mode type="button" aria-pressed="false" {(t("story_mode","User story"))} button #refine-mode type="button" aria-pressed="true" {(t("refine_mode","Refine model"))}}
      div #scope-mismatch .scope-mismatch hidden {p {(t("assistant_scope_mismatch","You are viewing a different part of the model. This discussion keeps its original focus."))} button #new-context-discussion type="button" {(t("assistant_new_context","Discuss the current view"))}}
      div #refine-scope-controls .scope-controls hidden {
       div .refinement-controls {label for="refinement-conversation" {(t("refinement_discussion","Discussion"))} select #refinement-conversation {} button #new-refinement type="button" {(t("new_refinement","New discussion"))}}
       details #refinement-scope-details open {
        summary {(t("refinement_context","Model context"))}
       div .scope-selectors {div {label for="refine-scope-kind" {(t("scope_kind","Change scope"))} select #refine-scope-kind {}} div {label for="refine-scope-target" {(t("scope_target_label","Focus"))} select #refine-scope-target {}}}
       div #scope-manifest role="status" aria-live="polite" {}
       }
      }
      div #chat-messages role="log" aria-live="polite" tabindex="0" aria-label="Discussion transcript" data-i18n-aria="refinement_transcript" {}
      div #suggestions {button type="button" data-prompt="webauthn" {(t("suggest_webauthn","Add passkeys to the sign-in flow"))} button type="button" data-prompt="audit" {(t("suggest_audit","Add an audit trail for authentication"))}}
      }
      form #chat-form {label for="chat-input" {(t("your_change","What would you like to change?"))} textarea #chat-input rows="4" required maxlength="16000" data-i18n-placeholder="chat_placeholder" placeholder="Change the login flow to add WebAuthn…" {} div .chat-form-footer {small {(t("preview_first","Preview first. You decide what to keep."))} button #send-chat .primary type="submit" {(t("generate","Generate proposal"))}}}
      p .privacy-note {(t("codex_note","Uses your selected local CLI and its authenticated model provider. Included model context is sent with your request."))}
     }
     dialog #model-edit-dialog aria-labelledby="model-edit-title" {
      div .panel-title {h2 #model-edit-title {(t("edit_card","Edit card"))} button #model-edit-close .icon-button type="button" aria-label="Close editor" data-i18n-aria="close_model_edit" {"×"}}
      form #model-edit-form {
       fieldset #model-edit-fields {legend .sr-only {(t("card_values","Card values"))} div #model-edit-values {} div #model-edit-properties {}
        div .property-add {label for="model-edit-key" {(t("property_key","Property key"))} input #model-edit-key; label for="model-edit-value" {(t("property_value","Property value"))} input #model-edit-value; button #model-edit-add type="button" {(t("add_property","Add property"))}}
       }
       p #model-edit-status role="status" aria-live="polite" {}
       details #model-edit-review hidden {summary {(t("review_source_changes","Review source changes"))} div #model-edit-sources {}}
       div .dialog-actions {button #model-edit-validate type="submit" {(t("validate_model_edits","Validate changes"))} button #model-edit-save .primary type="button" disabled {(t("save_model_edits","Save changes"))}}
      }
     }
     dialog #proposal-source-dialog aria-labelledby="proposal-source-title" {
      div .panel-title {h2 #proposal-source-title {(t("review_proposed_source","Review proposed source"))} button #close-proposal-source .icon-button type="button" aria-label="Close proposal source" data-i18n-aria="close_proposal_source" {"×"}}
      div .source-toolbar {label for="proposal-source-file" {(t("module","Module"))} select #proposal-source-file {} span #proposal-source-status {}}
      p #proposal-source-revision .proposal-base {}
      div .proposal-source-grid {div {label for="proposal-before" {(t("proposal_before","Saved source at proposal start"))} textarea #proposal-before readonly spellcheck="false" {}} div {label for="proposal-after" {(t("proposal_after","Proposed source"))} textarea #proposal-after readonly spellcheck="false" {}}}
     }
     dialog #source-dialog aria-labelledby="source-title" {div .panel-title {div {span .eyebrow {(t("source_of_truth","SOURCE OF TRUTH"))} h2 id="source-title" {(t("kcl_workspace","KCL workspace"))}} button #close-source .icon-button aria-label="Close source" data-i18n-aria="close_source" {"×"}}
      div .source-toolbar {label for="source-file" {(t("module","Module"))} select #source-file {} span #draft-state {} (button("delete-module","delete_module","Mark for deletion")) button #restore-module type="button" hidden {(t("restore_module","Restore module"))}}
      label for="kcl-editor" .sr-only {(t("kcl_source","KCL source code"))} textarea #kcl-editor spellcheck="false" autocapitalize="off" autocomplete="off" {}
      div #batch-actions hidden {ul #pending-changes {} div .dialog-actions {(button("validate-changes","validate_changes","Validate all changes")) (button("save-changes","save_changes","Save all changes"))}}
      pre #validation-result role="status" aria-live="polite" {}
      div .dialog-actions {button #history type="button" {(t("history","Revision history"))} div .toolbar-spacer {} (button("validate-source","validate","Validate & preview")) button #save-source .primary type="button" {(t("save","Save module"))}}
     }
     dialog #generations-dialog aria-labelledby="generations-title" {
      div .panel-title {h2 #generations-title {(t("gen_title","From specification to tested code"))} button #close-generations .icon-button type="button" aria-label="Close code generation" data-i18n-aria="gen_close" {"×"}}
      p .generation-intro {(t("gen_intro","Generate tests first, observe failure, then implement and verify. Review the source and evidence before downloading."))}
      div .spec-toolbar {div {label for="generation-specification" {(t("gen_specification","Reviewed specification"))} select #generation-specification {}} div {label for="generation-profile" {(t("gen_profile","Generator"))} select #generation-profile {}} button #generation-generate .primary type="button" {(t("gen_generate","Generate code"))}}
      div #generation-profile-details {}
      p .generation-requirements {(t("gen_requirements","Requires an authenticated local assistant CLI and the selected generator’s prepared container image. Model files stay unchanged."))}
      label for="generation-selection" {(t("gen_history","Generation history"))} select #generation-selection {}
      p #generation-notice role="status" {}
      p #generation-status role="status" aria-live="polite" {}
      p #generation-provenance {}
      div #generation-summary {}
      div .generation-grid {
       section {h3 {(t("gen_cases","Acceptance tests"))} div #generation-cases {}}
       section {h3 {(t("gen_source","Generated source"))} label for="generation-file-select" {(t("gen_file","Source file"))} select #generation-file-select {} pre #generation-source tabindex="0" {}}
      }
      details .generation-evidence {summary {(t("gen_evidence","Execution evidence"))} pre #generation-evidence tabindex="0" {}}
      div .dialog-actions {button #generation-review type="button" disabled {(t("gen_review","Review this code and evidence"))} button #generation-download-tar type="button" disabled {(t("gen_tar","Download code (.tar)"))} button #generation-download-json type="button" disabled {(t("gen_json","Download evidence and files"))}}
     }
     dialog #specifications-dialog aria-labelledby="specifications-title" {
      div .panel-title {h2 #specifications-title {(t("project_specifications","Project specifications"))} button #close-specifications .icon-button type="button" aria-label="Close specifications" data-i18n-aria="close_specifications" {"×"}}
      p .spec-intro {(t("spec_intro","Turn your saved model and interview decisions into traceable specifications. Review the result before relying on it."))}
      div .spec-toolbar {div {label for="spec-selection" {(t("spec_history","Generated specifications"))} select #spec-selection {}} button #spec-generate .primary type="button" {(t("spec_generate","Generate specifications"))}}
      p #spec-notice role="status" {}
      p #spec-status role="status" aria-live="polite" {}
      p #spec-provenance {}
      div #spec-summaries {}
      div #spec-sections {}
      details #spec-evidence-panel {summary {(t("spec_evidence","Captured evidence"))} label for="spec-evidence-select" {(t("spec_source_record","Source record"))} select #spec-evidence-select {} pre #spec-evidence tabindex="0" {}}
      div .dialog-actions {button #spec-generate-code type="button" disabled {(t("gen_prepare","Generate code from this specification"))} button #spec-more type="button" hidden {(t("spec_more","Show more sections"))} button #spec-review type="button" disabled {(t("spec_review","Mark as reviewed"))} button #spec-download-markdown type="button" disabled {(t("spec_download_markdown","Download Markdown"))} button #spec-download-json type="button" disabled {(t("spec_download_json","Download source bundle"))}}
     }
     dialog #decisions-dialog aria-labelledby="decisions-title" {
      div .panel-title {h2 #decisions-title {(t("project_decisions","Project decisions"))} button #close-decisions .icon-button type="button" aria-label="Close decisions" data-i18n-aria="close_decisions" {"×"}}
      p .decisions-intro {(t("decisions_intro","Every interview answer preserves the alternatives and actual choice as a project ADR."))}
      div #decision-list {}
      div .dialog-actions {button #export-decisions type="button" {(t("export_decisions","Export ADRs"))}}
     }
     dialog #small-dialog aria-labelledby="small-title" {form #small-form {h2 #small-title {} label #small-label for="small-input" {} input #small-input required; div #small-content {} div .dialog-actions {button #small-cancel type="button" {(t("cancel","Cancel"))} button #small-submit .primary type="submit" {(t("create","Create"))}}}}
     (preferences_dialog())
     div #toast role="status" aria-live="polite" hidden {}
     noscript {p {"JavaScript modules are required for the interactive architecture canvas. / インタラクティブな図には JavaScript が必要です。"}}
    }
    }
    }
}

pub async fn projects() -> Markup {
    html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8"; meta name="viewport" content="width=device-width, initial-scale=1";
                meta name="theme-color" content="#f5f4ef";
                title {"SysGraf · Projects"}
                link rel="stylesheet" href="/static/style.css";
                link rel="icon" href="/static/icon.svg" type="image/svg+xml";
                script type="module" src="/static/projects.js" {}
            }
            body .projects-home {
                a .skip href="#project-heading" {(t("skip_projects","Skip to projects"))}
                header .topbar {
                    a .brand href="/" aria-label="SysGraf" {span .brand-mark aria-hidden="true" {"s"} "sysgraf"}
                    div .top-actions {
                        (button("open-preferences","preferences","Preferences"))
                        label for="locale" .sr-only {(t("language","Language"))}
                        select #locale {option value="en" {"English"} option value="ja" {"日本語"} option value="en-ja" {"English → 日本語"} option value="ja-en" {"日本語 → English"}}
                    }
                }
                (preferences_dialog())
                main .project-home {
                    section .project-intro {
                        span .eyebrow {(t("project_eyebrow","FROM A STORY TO A SYSTEM"))}
                        h1 #project-heading {(t("your_projects","Your projects"))}
                        p {(t("project_intro","Give your domain a home. Stories, models, decisions and specifications stay together."))}
                    }
                    div .project-layout {
                        section aria-labelledby="existing-projects-title" {
                            h2 #existing-projects-title {(t("open_project","Open a project"))}
                            div #project-list .project-grid aria-live="polite" {}
                        }
                        section .create-project-card aria-labelledby="create-project-title" {
                            span .project-glyph aria-hidden="true" {"✳"}
                            h2 #create-project-title {(t("create_project","Create project"))}
                            p {(t("project_create_hint","Start with a name. Your first user story comes next."))}
                            form #project-form {
                                label for="project-name" {(t("project_name_label","Project name"))}
                                input #project-name name="name" required maxlength="120" autocomplete="off";
                                label for="project-description" {(t("project_description","Project description"))}
                                textarea #project-description name="description" rows="3" maxlength="4000" {}
                                button #create-project .primary type="submit" {(t("create_project","Create project"))}
                            }
                            p #project-error role="alert" {}
                            p #project-status role="status" aria-live="polite" {}
                        }
                    }
                }
            }
        }
    }
}
