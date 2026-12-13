//! Shared, discoverable automation contract for HTTP, sgf, MCP and WebMCP.
use super::*;
use std::collections::VecDeque;
use std::time::Instant;
use tokio::sync::oneshot;

pub const ACTIONS: &[&str] = &[
    "operation_dismiss",
    "preferences_open",
    "preferences_close",
    "assistant_engine",
    "state",
    "refresh",
    "locale",
    "context",
    "intent",
    "search",
    "select",
    "details_close",
    "behavior_open",
    "behavior_close",
    "context_create_open",
    "context_edit_open",
    "concept_create_open",
    "concept_remove_open",
    "concept_references_page",
    "card_edit_open",
    "relationship_edit_open",
    "relationship_create_open",
    "relationship_remove_open",
    "step_create_open",
    "step_remove_open",
    "transition_create_open",
    "transition_remove_open",
    "step_edit_open",
    "transition_edit_open",
    "card_edit_state",
    "card_edit_set",
    "card_edit_property",
    "card_edit_sketch",
    "card_edit_validate",
    "card_edit_save",
    "card_edit_close",
    "view",
    "scenario",
    "scenario_search",
    "scenario_search_close",
    "tree_expand",
    "labels",
    "fit",
    "zoom",
    "pan",
    "source_open",
    "source_close",
    "draft_get",
    "draft_set",
    "draft_discard",
    "draft_validate",
    "draft_save",
    "drafts_preview",
    "drafts_save",
    "module_delete",
    "module_restore",
    "module_create",
    "history_open",
    "history_restore",
    "chat_open",
    "chat_close",
    "chat_prompt",
    "scope",
    "refinement_new",
    "refinement_open",
    "proposal_review",
    "proposal_file",
    "proposal_review_close",
    "proposal_preview",
    "proposal_discard",
    "export",
    "new_story",
    "story_open",
    "story_review",
    "project_open",
    "decision_open",
    "decisions_open",
    "decisions_close",
    "generations_open",
    "generations_close",
    "generation_state",
    "generation_select",
    "generation_specification",
    "generation_profile",
    "generation_generate",
    "generation_review",
    "generation_download",
    "generation_file",
    "specifications_open",
    "specifications_close",
    "specification_state",
    "specification_select",
    "specification_generate",
    "specification_review",
    "specification_download",
    "specification_evidence",
    "specification_more",
];

pub fn catalog() -> Vec<Value> {
    let string = json!({"type":"string"});
    let edit = json!({"file":string,"source":string,"revision":string});
    let mut tools = Vec::new();
    let mut add = |name: &str,
                   description: &str,
                   mut props: Value,
                   required: Vec<&str>,
                   read: bool| {
        if !name.starts_with("project_") && !name.starts_with("preferences_") {
            props["project"] = json!({"type":"string","description":"Project ID from project_list. Defaults to current scoped project or the example project."});
        }
        tools.push(json!({"name":name,"description":description,"inputSchema":{"type":"object","properties":props,"required":required,"additionalProperties":false},"annotations":{"readOnlyHint":read,"destructiveHint":!read,"openWorldHint":matches!(name,"proposal_create"|"proposal_create_scoped"|"interview_start"|"interview_answer"|"interview_retry"|"specification_start"|"generation_start"|"browser_generation_generate"|"browser_specification_generate")}}));
    };
    add(
        "project_list",
        "List projects and their IDs.",
        json!({}),
        vec![],
        true,
    );
    add(
        "project_create",
        "Create an isolated empty project. Use its id in subsequent tool arguments.",
        json!({"name":string,"description":string}),
        vec!["name"],
        false,
    );
    add(
        "workspace_get",
        "Read all KCL files, compiled graph and current revision.",
        json!({}),
        vec![],
        true,
    );
    add(
        "operation_start",
        "Run a model read, validation or save in a bounded background job. Choose the project here, not inside arguments. Poll operation_get; cancelling a running save is prohibited.",
        json!({"tool":{"type":"string","enum":operations::TOOLS},"arguments":{"type":"object","additionalProperties":{}}}),
        vec!["tool", "arguments"],
        false,
    );
    add(
        "operation_get",
        "Read a background model operation, including its terminal result or original error. Results are bounded and retained until evicted or server restart.",
        json!({"id":string}),
        vec!["id"],
        true,
    );
    add(
        "operation_list",
        "List retained background operations in this project without large result payloads.",
        json!({}),
        vec![],
        true,
    );
    add(
        "operation_cancel",
        "Cancel a queued operation or running read/validation. A running save must complete through its atomic publication boundary.",
        json!({"id":string}),
        vec!["id"],
        false,
    );
    add(
        "model_export",
        "Export the compiled model and authored KCL files without lossy conversion.",
        json!({}),
        vec![],
        true,
    );
    add(
        "model_preview",
        "Validate a replacement/new module against the current revision without saving.",
        edit.clone(),
        vec!["file", "source", "revision"],
        true,
    );
    add(
        "model_save",
        "Validate and atomically save a replacement/new module with revision check and backup.",
        edit,
        vec!["file", "source", "revision"],
        false,
    );
    for (name, read) in [
        ("model_changes_preview", true),
        ("model_changes_save", false),
    ] {
        add(
            name,
            "Validate a complete KCL change set; save atomically with revision check and backup when requested. Map filenames to replacement source or null to delete.",
            json!({"changes":{"type":"object","additionalProperties":{"type":["string","null"]}},"revision":string}),
            vec!["changes", "revision"],
            read,
        );
    }
    for (name, read) in [("model_edits_preview", true), ("model_edits_save", false)] {
        add(
            name,
            "Edit authored KCL fields by model path using value, or remove:true for an optional node/occurrence sketch. Preview returns validated source changes; save rechecks revision and publishes atomically with backup. Ambiguous or computed ownership is rejected.",
            json!({"revision":string,"edits":{"type":"array","minItems":1,"maxItems":256,"items":{"oneOf":[{"type":"object","properties":{"path":{"type":"array","minItems":1,"items":{"type":"string"}},"value":{}},"required":["path","value"],"additionalProperties":false},{"type":"object","properties":{"path":{"type":"array","minItems":1,"items":{"type":"string"}},"remove":{"type":"boolean","enum":[true]}},"required":["path","remove"],"additionalProperties":false}]}}}),
            vec!["revision", "edits"],
            read,
        );
    }
    for (name, read) in [
        ("context_create_preview", true),
        ("context_create_save", false),
    ] {
        add(
            name,
            "Create one bounded context in a literal KCL module. Preview returns validated source without publishing; save checks revision, preserves unrelated model semantics and backs up source.",
            json!({"revision":string,"id":string,"file":string,"name":{"type":"object","required":["en"],"additionalProperties":{"type":"string"}}}),
            vec!["revision", "id", "file", "name"],
            read,
        );
    }
    for (name, read) in [
        ("concept_create_preview", true),
        ("concept_create_save", false),
    ] {
        let text =
            json!({"type":"object","required":["en"],"additionalProperties":{"type":"string"}});
        let link = json!({"type":"object","properties":{"from":string,"to":string,"label":text},"required":["from","to","label"],"additionalProperties":false});
        let sketch = json!({"type":"object","properties":{
            "title":text,
            "elements":{"type":"array","maxItems":32,"items":{"type":"object","properties":{
                "id":string,"kind":{"type":"string","enum":["text","field","action"]},"label":text,"value":text
            },"required":["id","kind","label"],"additionalProperties":false}}
        },"required":["title","elements"],"additionalProperties":false});
        let node = json!({"type":"object","properties":{
            "kind":{"type":"string","enum":["principal","intent","command","event","service","aggregate","entity","api","view","policy","read_model","value_object","external_system","event_handler"]},
            "name":text,"description":text,"context":string,"intent":string,
            "x":{"type":"number","minimum":0,"maximum":100000},"y":{"type":"number","minimum":0,"maximum":100000},
            "properties":{"type":"object","additionalProperties":{"type":"string"}},"sketch":sketch},
            "required":["kind","name","description","context","intent","x","y","properties"],"additionalProperties":false});
        add(
            name,
            "Create one domain concept with optional incident relationships in a literal KCL module. Event handlers require an incoming event subscription in the same change. Preview reviews source without publishing; save validates references, checks revision, preserves unrelated semantics and backs up source.",
            json!({"revision":string,"id":string,"file":string,"node":node,"links":{"type":"object","additionalProperties":link}}),
            vec!["revision", "id", "file", "node"],
            read,
        );
    }
    add(
        "concept_references",
        "Read all semantic references to a concept in stable pages at an exact model revision. Offset defaults to 0; limit defaults to 50 and is at most 100. Returns total and model-key paths. Removal errors contain only a bounded diagnostic sample; use this tool for the full report.",
        json!({"revision":string,"id":string,"offset":{"type":"integer","minimum":0},"limit":{"type":"integer","minimum":1,"maximum":100}}),
        vec!["revision", "id"],
        true,
    );
    for (name, read) in [
        ("concept_remove_preview", true),
        ("concept_remove_save", false),
    ] {
        add(
            name,
            "Remove one unreferenced concept from literal KCL source. References block removal; error detail is a bounded sample of model paths. Use concept_references to inspect every reference. Preview reviews the exact source without publishing; save checks revision, preserves unrelated semantics and creates a backup. No cascade.",
            json!({"revision":string,"id":string}),
            vec!["revision", "id"],
            read,
        );
    }
    for (name, read) in [
        ("relationship_create_preview", true),
        ("relationship_create_save", false),
    ] {
        add(
            name,
            "Create a domain relationship in a literal KCL relationship map or a new module. Preview validates without publication; save checks revision and backs up source. Existing IDs and unrelated semantic changes are rejected.",
            json!({"revision":string,"id":string,"file":string,"from":string,"to":string,"label":{"type":"object","required":["en"],"additionalProperties":{"type":"string"}}}),
            vec!["revision", "id", "file", "from", "to", "label"],
            read,
        );
    }
    for (name, read) in [
        ("relationship_remove_preview", true),
        ("relationship_remove_save", false),
    ] {
        add(
            name,
            "Remove exactly one domain relationship while retaining its concepts. Preview validates source and references without publication; save checks revision and backs up source. Ambiguous or computed ownership is rejected.",
            json!({"revision":string,"id":string}),
            vec!["revision", "id"],
            read,
        );
    }
    for (name, read) in [
        ("scenario_step_create_preview", true),
        ("scenario_step_create_save", false),
    ] {
        add(
            name,
            "Change one scenario occurrence or transition without changing shared concepts or inventing connections. Preview returns reviewed source; save validates, checks revision and backs up source. Computed or ambiguous ownership is rejected.",
            json!({"revision":string,"scenario":string,"id":string,"node":string,"order":{"type":"integer","minimum":1,"maximum":100000},"description":{"type":"object","required":["en"],"additionalProperties":{"type":"string"}}}),
            vec!["revision", "scenario", "id", "node", "order", "description"],
            read,
        );
    }
    for (name, read) in [
        ("scenario_step_remove_preview", true),
        ("scenario_step_remove_save", false),
    ] {
        add(
            name,
            "Remove an occurrence and its incident scenario transitions; preserve shared concepts and other occurrences. Preview returns reviewed source; save validates, checks revision and backs up source. Computed or ambiguous ownership is rejected.",
            json!({"revision":string,"scenario":string,"id":string}),
            vec!["revision", "scenario", "id"],
            read,
        );
    }
    for (name, read) in [
        ("scenario_transition_create_preview", true),
        ("scenario_transition_create_save", false),
    ] {
        add(
            name,
            "Change one scenario occurrence or transition without changing shared concepts or inventing connections. Preview returns reviewed source; save validates, checks revision and backs up source. Computed or ambiguous ownership is rejected.",
            json!({"revision":string,"scenario":string,"id":string,"from":string,"to":string,"label":{"type":"object","required":["en"],"additionalProperties":{"type":"string"}}}),
            vec!["revision", "scenario", "id", "from", "to", "label"],
            read,
        );
    }
    for (name, read) in [
        ("scenario_transition_remove_preview", true),
        ("scenario_transition_remove_save", false),
    ] {
        add(
            name,
            "Change one scenario occurrence or transition without changing shared concepts or inventing connections. Preview returns reviewed source; save validates, checks revision and backs up source. Computed or ambiguous ownership is rejected.",
            json!({"revision":string,"scenario":string,"id":string}),
            vec!["revision", "scenario", "id"],
            read,
        );
    }
    let scope_kind = json!({"type":"string","enum":["project","context","intent","node","module"]});
    let scope_input = json!({"type":"object","properties":{"kind":scope_kind,"id":string},"required":["kind","id"],"additionalProperties":false});
    let drafts = json!({"type":"object","additionalProperties":{"type":["string","null"]}});
    add(
        "scope_preview",
        "Inspect editable, read-only and omitted modules for a revision-checked modeling focus, including optional browser drafts.",
        json!({"kind":scope_kind,"id":string,"revision":string,"drafts":drafts}),
        vec!["kind", "id", "revision"],
        true,
    );
    add(
        "refinement_create",
        "Start an empty project-owned modeling discussion; follow up with proposal_create_scoped and its conversation ID.",
        json!({}),
        vec![],
        false,
    );
    add(
        "refinement_list",
        "List project-owned refinement discussions and recover their durable proposal outcomes.",
        json!({}),
        vec![],
        true,
    );
    add(
        "refinement_get",
        "Read a complete refinement transcript including requests, scopes, revisions and outcomes.",
        json!({"id":string}),
        vec!["id"],
        true,
    );
    add(
        "proposal_create_scoped",
        "Ask the selected local assistant for a multi-module proposal inside an explicit modeling scope; includes permitted drafts and requires explicit proposal_apply.",
        json!({"scope":scope_input,"revision":string,"prompt":string,"locale":{"type":"string","enum":["en","ja","en-ja","ja-en"]},"drafts":drafts,"conversation":string,"engine":{"type":"string","enum":["codex","agy","claude"]}}),
        vec!["scope", "revision", "prompt", "locale"],
        false,
    );
    add(
        "proposal_create",
        "Ask the preferred local assistant for a validated KCL proposal. Does not apply it. Poll proposal_get.",
        json!({"file":string,"source":string,"revision":string,"prompt":string,"locale":{"type":"string","enum":["en","ja"]}}),
        vec!["file", "source", "revision", "prompt", "locale"],
        false,
    );
    for (name, desc, read) in [
        (
            "proposal_get",
            "Read proposal status, source, summary and validated model.",
            true,
        ),
        (
            "proposal_apply",
            "Apply a ready proposal, checking its base revision.",
            false,
        ),
        (
            "proposal_discard",
            "Discard a ready proposal durably. Legacy failed proposals may also be discarded; running/applied proposals cannot.",
            false,
        ),
    ] {
        add(name, desc, json!({"id":string}), vec!["id"], read);
    }
    add(
        "history_list",
        "List saved source revisions.",
        json!({}),
        vec![],
        true,
    );
    add(
        "history_get",
        "Read all authored files from a historical revision.",
        json!({"revision":string}),
        vec!["revision"],
        true,
    );
    add(
        "browser_list",
        "List connected browser tab IDs. Specify a client when multiple tabs are open.",
        json!({}),
        vec![],
        true,
    );
    add(
        "preferences_get",
        "Read the global preferred assistant CLI and installed engine catalog.",
        json!({}),
        vec![],
        true,
    );
    add(
        "preferences_set",
        "Set the global preferred assistant CLI using the current preference revision. Does not change existing discussions or CLI accounts.",
        json!({"engine":{"type":"string","enum":["codex","agy","claude"]},"revision":string}),
        vec!["engine", "revision"],
        false,
    );
    add(
        "generation_profiles",
        "List installed generator profiles and bilingual language, framework and toolchain capabilities without reading project content.",
        json!({}),
        vec![],
        true,
    );
    let profile_ids: Vec<_> = crate::generator_profiles::Registry::builtin()
        .catalog()
        .into_iter()
        .map(|profile| profile.id)
        .collect();
    add(
        "generation_start",
        "Generate code with an installed profile from a reviewed specification artifact using the preferred local assistant and an isolated container runtime. Poll generation_get; tests must fail before implementation and pass afterwards.",
        json!({"specification":string,"artifact_hash":string,"generator":{"type":"string","enum":profile_ids}}),
        vec!["specification", "artifact_hash", "generator"],
        false,
    );
    add(
        "generation_list",
        "List this project's persistent code-generation jobs.",
        json!({}),
        vec![],
        true,
    );
    add(
        "generation_get",
        "Read code-generation status and provenance without source or execution logs.",
        json!({"id":string}),
        vec!["id"],
        true,
    );
    add(
        "generation_bundle",
        "Read captured reviewed specifications, generated files, and actual test execution evidence, including failed or interrupted jobs.",
        json!({"id":string}),
        vec!["id"],
        true,
    );
    add(
        "generation_review",
        "Record review of the exact generated code and execution-evidence fingerprint. Does not execute or deploy code.",
        json!({"id":string,"artifact_hash":string}),
        vec!["id", "artifact_hash"],
        false,
    );
    add(
        "generation_export",
        "Download a reviewed generation as a base64 TAR archive or JSON file bundle with provenance and actual test evidence.",
        json!({"id":string,"artifact_hash":string,"format":{"type":"string","enum":["json","tar"]}}),
        vec!["id", "artifact_hash", "format"],
        true,
    );
    add(
        "specification_start",
        "Generate an unreviewed specification from the saved project revision and interview decisions using the preferred local assistant. Poll specification_get.",
        json!({"revision":string}),
        vec!["revision"],
        false,
    );
    add(
        "specification_list",
        "List this project's persistent specification jobs.",
        json!({}),
        vec![],
        true,
    );
    add(
        "specification_get",
        "Read specification job status and captured revision without retrieving source files.",
        json!({"id":string}),
        vec!["id"],
        true,
    );
    add(
        "specification_bundle",
        "Retrieve a completed specification and its review status with all captured KCL sources, model, interview decisions and provenance.",
        json!({"id":string}),
        vec!["id"],
        true,
    );
    add(
        "specification_review",
        "Record review of the exact artifact fingerprint returned by specification_bundle. This does not change source or certify tests.",
        json!({"id":string,"artifact_hash":string}),
        vec!["id", "artifact_hash"],
        false,
    );
    add(
        "specification_export",
        "Download Markdown or JSON with captured source provenance and review status.",
        json!({"id":string,"format":{"type":"string","enum":["markdown","json"]},"locale":{"type":"string","enum":["en","ja","en-ja","ja-en"]}}),
        vec!["id", "format", "locale"],
        true,
    );
    add(
        "interview_list",
        "List this project's persistent story interviews.",
        json!({}),
        vec![],
        true,
    );
    add(
        "interview_start",
        "Start a guided user-story interview. The selected assistant asks one question with options and one explained recommendation. Poll interview_get.",
        json!({"story":string,"locale":{"type":"string","enum":["en","ja","en-ja","ja-en"]},"engine":{"type":"string","enum":["codex","agy","claude"]}}),
        vec!["story", "locale"],
        false,
    );
    add(
        "interview_get",
        "Read interview state, current question, answers and validated model proposal.",
        json!({"id":string}),
        vec!["id"],
        true,
    );
    add(
        "interview_answer",
        "Answer the current question using option ID or free text (not both). version must match interview_get. Poll for the next question or proposal.",
        json!({"id":string,"version":{"type":"number"},"answer":string,"option":string,"engine":{"type":"string","enum":["codex","agy","claude"]}}),
        vec!["id", "version"],
        false,
    );
    add(
        "interview_retry",
        "Retry a failed/interrupted interview without losing saved answers. version must match current state.",
        json!({"id":string,"version":{"type":"number"},"engine":{"type":"string","enum":["codex","agy","claude"]}}),
        vec!["id", "version"],
        false,
    );
    add(
        "interview_apply",
        "Apply a validated ready interview proposal using its captured revision; creates a source backup.",
        json!({"id":string}),
        vec!["id"],
        false,
    );
    add(
        "decision_list",
        "Read project ADRs derived from complete saved interview answers, including every alternative and the actual choice.",
        json!({}),
        vec![],
        true,
    );
    add(
        "decision_export",
        "Export project ADRs as Markdown or JSON with stable IDs and behavior-specification seeds; no model changes.",
        json!({"id":string,"locale":{"type":"string","enum":["en","ja","en-ja","ja-en"]},"format":{"type":"string","enum":["markdown","json"]}}),
        vec![],
        true,
    );
    let properties = json!({"client":string,"action":{"type":"string","enum":ACTIONS},"value":string,"file":string,"source":string,"revision":string,"id":string,"x":{"type":"number"},"y":{"type":"number"}});
    add(
        "browser_control",
        "Control the open app and read view/draft state. An acknowledgement confirms execution; requires a connected tab. action lists every available browser capability.",
        properties.clone(),
        vec!["action"],
        false,
    );
    for action in ACTIONS {
        let mut props = properties.clone();
        props.as_object_mut().unwrap().remove("action");
        let (description, required): (&str, Vec<&str>) = match *action {
            "operation_dismiss" => (
                "Dismiss a completed operation notice by id without deleting its retained server result. Active work cannot be dismissed; use operation_cancel where allowed. browser_state.operations lists visible notices.",
                vec!["id"],
            ),
            "preferences_open" => ("Open application preferences.", vec![]),
            "preferences_close" => (
                "Close preferences without saving pending form changes.",
                vec![],
            ),
            "assistant_engine" => (
                "Select codex, agy or claude for this assistant session without changing the preferred CLI.",
                vec!["value"],
            ),
            "decision_open" => (
                "Open the recorded project decision whose ID is supplied in value, focusing its evidence card.",
                vec!["value"],
            ),
            "project_open" => (
                "Navigate the selected browser tab to project ID in value. Returns an acknowledged navigation request.",
                vec!["value"],
            ),
            "new_story" => (
                "Open the guided interview form for a new user story.",
                vec![],
            ),
            "story_review" => (
                "Review every source change in a ready interview without modifying drafts.",
                vec!["id"],
            ),
            "story_open" => (
                "Open a persistent story interview by id, including its question or proposed model.",
                vec!["id"],
            ),
            "locale" => (
                "Set card language/order. value: en, ja, en-ja, ja-en.",
                vec!["value"],
            ),
            "context" => (
                "Focus a bounded context by ID in value; all shows every context.",
                vec!["value"],
            ),
            "intent" => (
                "Focus an intent ID in value; empty string clears focus.",
                vec!["value"],
            ),
            "search" => (
                "Filter visible nodes using text in value; empty string clears search.",
                vec!["value"],
            ),
            "step_create_open" => (
                "Add an occurrence of an existing domain concept. Scenario ID in id, concept ID in value. Shared card_edit tools inspect, validate and save.",
                vec!["id", "value"],
            ),
            "step_remove_open" => (
                "Review removal of an occurrence and its incident scenario transitions. Scenario ID in id, step ID in value. Shared domain concepts remain.",
                vec!["id", "value"],
            ),
            "transition_create_open" => (
                "Add a scenario connection. Scenario ID in id, starting step ID in value. Shared card_edit tools select endpoints and labels before review/save.",
                vec!["id", "value"],
            ),
            "transition_remove_open" => (
                "Review removal of a scenario connection. Scenario ID in id, transition ID in value. Shared card_edit tools validate/save; steps remain.",
                vec!["id", "value"],
            ),
            "step_edit_open" => (
                "Open a scenario occurrence editor. Scenario ID in id, step ID in value. Shared card_edit tools read/edit/validate/save the form.",
                vec!["id", "value"],
            ),
            "transition_edit_open" => (
                "Open a scenario transition editor. Scenario ID in id, transition ID in value. Endpoint options are occurrence IDs; use shared card_edit tools for the form.",
                vec!["id", "value"],
            ),
            "context_edit_open" => (
                "Edit bilingual names for the bounded context ID in value. Shared card_edit tools review and save source; stable IDs and references remain unchanged.",
                vec!["value"],
            ),
            "context_create_open" => (
                "Open bounded-context creation. Shared card_edit tools enter bilingual names, review source and save; works in empty projects.",
                vec![],
            ),
            "concept_remove_open" => (
                "Review removing the concept ID in value. Referenced concepts report blockers. Shared card_edit tools validate exact source and save with revision protection.",
                vec!["value"],
            ),
            "concept_references_page" => (
                "Move to the next or previous reference page in the open concept-removal dialog. card_edit_state exposes the revision, total and current paths. Paging rejects stale revisions and never saves changes.",
                vec!["value"],
            ),
            "concept_create_open" => (
                "Open the concept creation form in the current context. Shared card_edit tools inspect fields, choose DDD type and event subscription, review and save.",
                vec![],
            ),
            "relationship_create_open" => (
                "Open the new relationship form with source node ID in value. Shared card_edit tools inspect/set endpoints, bilingual labels and advanced source fields, then validate and save.",
                vec!["value"],
            ),
            "relationship_remove_open" => (
                "Open removal review for relationship ID in value. Shared card_edit_validate/card_edit_save review and apply removal, retaining connected concepts.",
                vec!["value"],
            ),
            "relationship_edit_open" => (
                "Open the relationship editor for link ID in value. Use card_edit_state/set/validate/save/close for the shared form; endpoint fields list valid options.",
                vec!["value"],
            ),
            "card_edit_open" => (
                "Open the card editor for node ID in value. Resolve drafts and proposal previews first.",
                vec!["value"],
            ),
            "card_edit_state" => (
                "Read the open card form, field IDs, model paths, values and validation status. The sketch object includes its draft value and stable element IDs for structure actions.",
                vec![],
            ),
            "card_edit_set" => (
                "Set field id from card_edit_state to string value; invalidates the reviewed candidate.",
                vec!["id", "value"],
            ),
            "card_edit_sketch" => (
                "Change the open screen sketch: value is create, add, remove, up, down, remove_sketch or keep_sketch. remove_sketch stages removal of the optional sketch; keep_sketch undoes it before saving. For add, id is an optional new element ID; remove/up/down require the existing element id. Changes require card_edit_validate and card_edit_save. Creating an occurrence override copies its inherited sketch.",
                vec!["value"],
            ),
            "card_edit_property" => (
                "Add a new property with key in id and string value to the open card form.",
                vec!["id", "value"],
            ),
            "card_edit_validate" => (
                "Validate the current card form and prepare source changes for review without saving.",
                vec![],
            ),
            "card_edit_save" => (
                "Save the validated card candidate atomically; requires card_edit_validate after the last edit.",
                vec![],
            ),
            "card_edit_close" => (
                "Close the card editor without saving pending form values.",
                vec![],
            ),
            "select" => (
                "Inspect the node ID in value and its relationships.",
                vec!["value"],
            ),
            "view" => (
                "Choose graph, list, swimlane, tree or cards in value.",
                vec!["value"],
            ),
            "scenario" => (
                "Select an authored scenario ID in value and show its swimlane occurrences; empty value shows dependency flow. IDs are in workspace_get.model.scenarios and browser_state.scenarios.",
                vec!["value"],
            ),
            "scenario_search" => (
                "Filter scenario choices by value across IDs, translated names/descriptions, owning use cases and contexts. Empty value clears the filter. Preserves the current flow; browser_state.scenarioSearch and scenarioMatches expose the query and matching IDs.",
                vec!["value"],
            ),
            "scenario_search_close" => (
                "Close scenario search and clear its query without changing the current flow. Restores focus to its toggle if focus was inside the search panel.",
                vec![],
            ),
            "tree_expand" => (
                "Expand or collapse tree groups. value is true or false; optional id comes from browser_state.treeGroups. Omit id for all visible groups. Requires tree view.",
                vec!["value"],
            ),
            "labels" => (
                "Set edge labels; value is the string true or false.",
                vec!["value"],
            ),
            "zoom" => ("Zoom the actual canvas; value is in or out.", vec!["value"]),
            "pan" => (
                "Pan the canvas by numeric x and y screen-pixel deltas.",
                vec!["x", "y"],
            ),
            "draft_set" => (
                "Set unsaved source for file. Retains base revision; does not save.",
                vec!["file", "source"],
            ),
            "module_create" => (
                "Create a new unsaved file; optional source defaults to an empty KCL module.",
                vec!["file"],
            ),
            "history_restore" => (
                "Load file from revision into a browser draft without saving.",
                vec!["revision"],
            ),
            "scope" => (
                "Select refinement scope in value and optional target id; open the assistant without submitting.",
                vec!["value"],
            ),
            "refinement_new" => (
                "Start a new discussion in the browser; no generation or model changes.",
                vec![],
            ),
            "refinement_open" => (
                "Open a saved project discussion and restore its pending proposal for review.",
                vec!["id"],
            ),
            "proposal_review" => (
                "Review every changed source file in a ready proposal without modifying drafts.",
                vec!["id"],
            ),
            "proposal_file" => (
                "Select file in the open read-only proposal review.",
                vec!["file"],
            ),
            "proposal_review_close" => ("Close the read-only proposal review.", vec![]),
            "proposal_preview" => (
                "Display the validated ready proposal identified by id.",
                vec!["id"],
            ),
            "chat_prompt" => (
                "Open assistant and fill prompt text from value; does not submit. Use proposal_create to generate.",
                vec!["value"],
            ),
            "refresh" => (
                "Reload saved workspace and clear visible proposal; retain browser drafts.",
                vec![],
            ),
            "export" => (
                "Return selected file's draft source and current visible model; no download dialog.",
                vec![],
            ),
            "state" => (
                "Read current language, filters, selection, panels and revision.",
                vec![],
            ),
            "source_open" => (
                "Open source editor. value or file selects filename; defaults to selected module.",
                vec![],
            ),
            "draft_get" => (
                "Read draft source and base revision for optional file, default selected module.",
                vec![],
            ),
            "draft_validate" => (
                "Validate selected draft or file and preview graph without saving.",
                vec![],
            ),
            "draft_save" => (
                "Validate and save selected draft or file with conflict check and backup.",
                vec![],
            ),
            "drafts_preview" => (
                "Validate and preview all browser drafts together without saving.",
                vec![],
            ),
            "drafts_save" => (
                "Validate and atomically save all browser drafts, including marked deletions.",
                vec![],
            ),
            "module_delete" => (
                "Mark a saved module for deletion; discard an unsaved module. Save all changes to publish.",
                vec![],
            ),
            "module_restore" => (
                "Restore a module marked for deletion, retaining any source draft.",
                vec![],
            ),
            "draft_discard" => (
                "Discard unsaved browser draft for optional file, default selected module.",
                vec![],
            ),
            "history_open" => (
                "Open history dialog for optional file, default selected module.",
                vec![],
            ),
            "proposal_discard" => (
                "Clear visible proposal and restore saved graph; server job remains available.",
                vec![],
            ),
            "fit" => ("Fit visible graph into canvas.", vec![]),
            "source_close" => ("Close source/history dialogs.", vec![]),
            "details_close" => ("Close element inspector and clear selection.", vec![]),
            "behavior_open" => (
                "Select a behavior case's owning intent and expand the case identified by value in the inspector. Expectations are not test execution results.",
                vec!["value"],
            ),
            "behavior_close" => (
                "Collapse a visible behavior case identified by value in the inspector.",
                vec!["value"],
            ),
            "chat_open" => ("Open assistant panel.", vec![]),
            "chat_close" => ("Close assistant panel.", vec![]),
            "decisions_open" => (
                "Open project ADRs with all interview alternatives and decisions.",
                vec![],
            ),
            "decisions_close" => ("Close project decision records.", vec![]),
            "generations_open" => (
                "Open this project's code-generation and review panel.",
                vec![],
            ),
            "generations_close" => ("Close the code-generation panel.", vec![]),
            "generation_state" => (
                "Read code-generation panel state, source filenames and acceptance cases.",
                vec![],
            ),
            "generation_select" => ("Select a generation job from generation_list.", vec!["id"]),
            "generation_profile" => ("Select an installed generator profile by ID.", vec!["id"]),
            "generation_specification" => (
                "Select a reviewed specification as input for generation.",
                vec!["id"],
            ),
            "generation_generate" => (
                "Generate code from the panel's reviewed specification with draft and offline protections.",
                vec![],
            ),
            "generation_review" => (
                "Review the code and evidence currently displayed by the panel.",
                vec![],
            ),
            "generation_download" => (
                "Download reviewed generated code; value is tar or json.",
                vec!["value"],
            ),
            "generation_file" => (
                "Display a generated source file; value is a path from generation_state.files.",
                vec!["value"],
            ),
            "specifications_open" => ("Open specification history and review panel.", vec![]),
            "specifications_close" => ("Close the specification panel.", vec![]),
            "specification_state" => (
                "Read selected specification, visible sections and captured evidence references.",
                vec![],
            ),
            "specification_select" => (
                "Select a specification by id from specification_list.",
                vec!["id"],
            ),
            "specification_generate" => (
                "Generate a specification from the saved model using the panel's draft protections.",
                vec![],
            ),
            "specification_review" => (
                "Mark the selected artifact as reviewed using its displayed fingerprint.",
                vec![],
            ),
            "specification_download" => (
                "Download the selected artifact; value is markdown or json.",
                vec!["value"],
            ),
            "specification_evidence" => (
                "Inspect a captured record. value is a JSON array [kind,id] from specification_state.sources.",
                vec!["value"],
            ),
            "specification_more" => ("Show the next group of specification sections.", vec![]),
            _ => unreachable!(),
        };
        let values = match *action {
            "assistant_engine" => Some(json!(["codex", "agy", "claude"])),
            "scope" => Some(json!(["project", "context", "intent", "node", "module"])),
            "locale" => Some(json!(["en", "ja", "en-ja", "ja-en"])),
            "view" => Some(json!(["graph", "list", "swimlane", "tree", "cards"])),
            "labels" | "tree_expand" => Some(json!(["true", "false"])),
            "zoom" => Some(json!(["in", "out"])),
            "concept_references_page" => Some(json!(["next", "previous"])),
            "specification_download" => Some(json!(["markdown", "json"])),
            "generation_download" => Some(json!(["tar", "json"])),
            _ => None,
        };
        if let Some(values) = values {
            props["value"]["enum"] = values;
        }
        props["client"]["description"] = json!(
            "Optional browser tab ID from browser_list; required when multiple tabs are open."
        );
        add(
            &format!("browser_{action}"),
            description,
            props,
            required,
            matches!(
                *action,
                "state"
                    | "card_edit_state"
                    | "draft_get"
                    | "export"
                    | "generation_state"
                    | "generation_download"
                    | "specification_state"
                    | "specification_download"
            ),
        );
    }
    tools
}

fn valid_value(schema: &Value, value: &Value) -> bool {
    if let Some(alternatives) = schema["oneOf"].as_array() {
        if alternatives
            .iter()
            .filter(|rule| valid_value(rule, value))
            .count()
            != 1
        {
            return false;
        }
        if schema.get("type").is_none() {
            return true;
        }
    }
    if schema.as_object().is_some_and(|object| object.is_empty()) {
        return true;
    }
    let matches = |kind: &Value| match kind.as_str() {
        Some("string") => value.is_string(),
        Some("boolean") => value.is_boolean(),
        Some("number") => value.is_number(),
        Some("integer") => value.as_f64().is_some_and(|number| number.fract() == 0.0),
        Some("array") => value.is_array(),
        Some("null") => value.is_null(),
        Some("object") => value.is_object(),
        _ => false,
    };
    let valid_type = schema["type"].as_array().map_or_else(
        || matches(&schema["type"]),
        |types| types.iter().any(matches),
    );
    if !valid_type
        || schema["enum"]
            .as_array()
            .is_some_and(|items| !items.contains(value))
    {
        return false;
    }
    if let Some(number) = value.as_f64()
        && (schema["minimum"].as_f64().is_some_and(|min| number < min)
            || schema["maximum"].as_f64().is_some_and(|max| number > max))
    {
        return false;
    }
    if let Some(items) = value.as_array() {
        return schema["minItems"]
            .as_u64()
            .is_none_or(|min| items.len() >= min as usize)
            && schema["maxItems"]
                .as_u64()
                .is_none_or(|max| items.len() <= max as usize)
            && items.iter().all(|item| valid_value(&schema["items"], item));
    }
    if let Some(object) = value.as_object() {
        if schema["required"].as_array().is_some_and(|keys| {
            keys.iter()
                .any(|key| key.as_str().is_none_or(|key| !object.contains_key(key)))
        }) {
            return false;
        }
        for (key, value) in object {
            let rule = schema["properties"]
                .get(key)
                .unwrap_or(&schema["additionalProperties"]);
            if !rule.is_object() || !valid_value(rule, value) {
                return false;
            }
        }
    }
    true
}

/// Validate the supported JSON-schema subset; reject misspelled/unknown inputs.
pub fn validate(name: &str, args: &Value) -> std::result::Result<(), String> {
    let tool = catalog()
        .into_iter()
        .find(|t| t["name"] == name)
        .ok_or("Unknown tool")?;
    let object = args.as_object().ok_or("Arguments must be an object")?;
    for required in tool["inputSchema"]["required"].as_array().unwrap() {
        if !object.contains_key(required.as_str().unwrap()) {
            return Err(format!("Missing {required}"));
        }
    }
    if !valid_value(&tool["inputSchema"], args) {
        return Err("Invalid arguments".into());
    }
    if name == "browser_control" {
        let mut args = args.clone();
        let action = args.as_object_mut().unwrap().remove("action").unwrap();
        validate(&format!("browser_{}", action.as_str().unwrap()), &args)?;
    }
    Ok(())
}
#[derive(Deserialize)]
pub(crate) struct Invocation {
    name: String,
    #[serde(default = "empty")]
    arguments: Value,
}
fn empty() -> Value {
    json!({})
}
pub(crate) async fn list() -> Json<Value> {
    Json(json!({"tools":catalog()}))
}
pub(crate) async fn call(
    State(app): State<App>,
    Json(input): Json<Invocation>,
) -> Result<Json<Value>> {
    dispatch(&app, &input.name, input.arguments).await.map(Json)
}
pub(crate) fn dispatch<'a>(
    app: &'a App,
    name: &'a str,
    mut args: Value,
) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<Value>> + Send + 'a>> {
    Box::pin(async move {
        validate(name, &args).map_err(|e| fail("invalid_arguments", e))?;
        if name == "preferences_get" {
            return providers::preferences(app).await;
        }
        if name == "preferences_set" {
            return providers::set_preferences(app, serde_json::from_value(args).map_err(io)?)
                .await;
        }
        // Installed capabilities belong to the application, not a project workspace.
        if name == "generation_profiles" {
            return Ok(
                json!({"profiles":crate::generator_profiles::Registry::builtin().catalog()}),
            );
        }
        let scoped = if let Some(project) = args.as_object_mut().unwrap().remove("project") {
            Some(projects::resolve(app, project.as_str().unwrap()).await?)
        } else if (name.starts_with("specification_") || name.starts_with("generation_"))
            && projects::current_id(app).is_none()
        {
            Some(projects::resolve(app, "demo").await?)
        } else {
            None
        };
        let app = scoped.as_ref().unwrap_or(app);
        let string = |key: &str| args[key].as_str().unwrap_or("").to_string();
        match name {
            "operation_start" => {
                operations::start(app, string("tool"), args["arguments"].clone()).await
            }
            "operation_get" => operations::get(app, &string("id")).await,
            "operation_cancel" => operations::cancel(app, &string("id")).await,
            "operation_list" => Ok(operations::list(app).await),
            "generation_start" => {
                generation_jobs::start(
                    app,
                    generation_jobs::Input {
                        specification: string("specification"),
                        artifact_hash: string("artifact_hash"),
                        generator: string("generator"),
                    },
                )
                .await
            }
            "generation_list" => generation_jobs::list(app).await,
            "generation_get" => generation_jobs::get(app, &string("id")).await,
            "generation_bundle" => generation_jobs::bundle(app, &string("id")).await,
            "generation_review" => {
                generation_jobs::review(
                    app,
                    &string("id"),
                    generation_jobs::ReviewInput {
                        artifact_hash: string("artifact_hash"),
                    },
                )
                .await
            }
            "generation_export" => {
                generation_jobs::export(
                    app,
                    &string("id"),
                    generation_jobs::ExportInput {
                        artifact_hash: string("artifact_hash"),
                        format: string("format"),
                    },
                )
                .await
            }
            "specification_start" => {
                specification_jobs::start(
                    app,
                    specification_jobs::Input {
                        revision: string("revision"),
                    },
                )
                .await
            }
            "specification_list" => specification_jobs::list(app).await,
            "specification_get" => specification_jobs::get(app, &string("id")).await,
            "specification_bundle" => specification_jobs::bundle(app, &string("id")).await,
            "specification_review" => {
                specification_jobs::review(
                    app,
                    &string("id"),
                    specification_jobs::ReviewInput {
                        artifact_hash: string("artifact_hash"),
                    },
                )
                .await
            }
            "specification_export" => {
                specification_jobs::export(
                    app,
                    &string("id"),
                    specification_jobs::ExportInput {
                        format: string("format"),
                        locale: string("locale"),
                    },
                )
                .await
            }
            "decision_list" => Ok(json!({"decisions":decisions::list(app).await?})),
            "decision_export" => decisions::export(app, &args).await,
            "project_list" => Ok(json!({"projects":projects::list(app).await?})),
            "project_create" => serde_json::to_value(
                projects::create(app, serde_json::from_value(args).map_err(io)?).await?,
            )
            .map_err(io),
            "interview_list" => Ok(json!({"interviews":interviews::list(app).await?})),
            "interview_start" => serde_json::to_value(
                interviews::start(
                    app,
                    serde_json::from_value(args).map_err(|e| fail("invalid_arguments", e))?,
                )
                .await?,
            )
            .map_err(io),
            "interview_get" => {
                serde_json::to_value(interviews::get(app, &string("id")).await?).map_err(io)
            }
            "interview_answer" => {
                let id = string("id");
                serde_json::to_value(
                    interviews::answer(
                        app,
                        &id,
                        serde_json::from_value(args).map_err(|e| fail("invalid_arguments", e))?,
                    )
                    .await?,
                )
                .map_err(io)
            }
            "interview_retry" => {
                let id = string("id");
                serde_json::to_value(
                    interviews::retry(
                        app,
                        &id,
                        serde_json::from_value(args).map_err(|e| fail("invalid_arguments", e))?,
                    )
                    .await?,
                )
                .map_err(io)
            }
            "interview_apply" => {
                serde_json::to_value(interviews::apply(app, &string("id")).await?).map_err(io)
            }
            "workspace_get" | "model_export" => {
                serde_json::to_value(snapshot(app).await?).map_err(io)
            }
            "model_preview" => Ok(preview(
                State(app.clone()),
                Json(serde_json::from_value(args).map_err(io)?),
            )
            .await?
            .0),
            "model_save" => {
                serde_json::to_value(persist(app, serde_json::from_value(args).map_err(io)?).await?)
                    .map_err(io)
            }
            "context_create_preview" => Ok(context_actions::create_preview(
                State(app.clone()),
                Json(serde_json::from_value(args).map_err(io)?),
            )
            .await?
            .0),
            "context_create_save" => serde_json::to_value(
                context_actions::create_save(
                    State(app.clone()),
                    Json(serde_json::from_value(args).map_err(io)?),
                )
                .await?
                .0,
            )
            .map_err(io),
            "concept_references" => Ok(concept_removal_actions::references(
                State(app.clone()),
                Json(serde_json::from_value(args).map_err(io)?),
            )
            .await?
            .0),
            "concept_remove_preview" => Ok(concept_removal_actions::preview(
                State(app.clone()),
                Json(serde_json::from_value(args).map_err(io)?),
            )
            .await?
            .0),
            "concept_remove_save" => serde_json::to_value(
                concept_removal_actions::save(
                    State(app.clone()),
                    Json(serde_json::from_value(args).map_err(io)?),
                )
                .await?
                .0,
            )
            .map_err(io),
            "concept_create_preview" => Ok(concept_actions::create_preview(
                State(app.clone()),
                Json(serde_json::from_value(args).map_err(io)?),
            )
            .await?
            .0),
            "concept_create_save" => serde_json::to_value(
                concept_actions::create_save(
                    State(app.clone()),
                    Json(serde_json::from_value(args).map_err(io)?),
                )
                .await?
                .0,
            )
            .map_err(io),
            "relationship_create_preview" => Ok(relationship_actions::create_preview(
                State(app.clone()),
                Json(serde_json::from_value(args).map_err(io)?),
            )
            .await?
            .0),
            "relationship_create_save" => serde_json::to_value(
                relationship_actions::create_save(
                    State(app.clone()),
                    Json(serde_json::from_value(args).map_err(io)?),
                )
                .await?
                .0,
            )
            .map_err(io),
            "relationship_remove_preview" => Ok(relationship_actions::remove_preview(
                State(app.clone()),
                Json(serde_json::from_value(args).map_err(io)?),
            )
            .await?
            .0),
            "relationship_remove_save" => serde_json::to_value(
                relationship_actions::remove_save(
                    State(app.clone()),
                    Json(serde_json::from_value(args).map_err(io)?),
                )
                .await?
                .0,
            )
            .map_err(io),
            "scenario_step_create_preview" => Ok(scenario_actions::step_create_preview(
                State(app.clone()),
                Json(serde_json::from_value(args).map_err(io)?),
            )
            .await?
            .0),
            "scenario_step_create_save" => serde_json::to_value(
                scenario_actions::step_create_save(
                    State(app.clone()),
                    Json(serde_json::from_value(args).map_err(io)?),
                )
                .await?
                .0,
            )
            .map_err(io),
            "scenario_step_remove_preview" => Ok(scenario_actions::step_remove_preview(
                State(app.clone()),
                Json(serde_json::from_value(args).map_err(io)?),
            )
            .await?
            .0),
            "scenario_step_remove_save" => serde_json::to_value(
                scenario_actions::step_remove_save(
                    State(app.clone()),
                    Json(serde_json::from_value(args).map_err(io)?),
                )
                .await?
                .0,
            )
            .map_err(io),
            "scenario_transition_create_preview" => {
                Ok(scenario_actions::transition_create_preview(
                    State(app.clone()),
                    Json(serde_json::from_value(args).map_err(io)?),
                )
                .await?
                .0)
            }
            "scenario_transition_create_save" => serde_json::to_value(
                scenario_actions::transition_create_save(
                    State(app.clone()),
                    Json(serde_json::from_value(args).map_err(io)?),
                )
                .await?
                .0,
            )
            .map_err(io),
            "scenario_transition_remove_preview" => {
                Ok(scenario_actions::transition_remove_preview(
                    State(app.clone()),
                    Json(serde_json::from_value(args).map_err(io)?),
                )
                .await?
                .0)
            }
            "scenario_transition_remove_save" => serde_json::to_value(
                scenario_actions::transition_remove_save(
                    State(app.clone()),
                    Json(serde_json::from_value(args).map_err(io)?),
                )
                .await?
                .0,
            )
            .map_err(io),
            "model_edits_preview" => Ok(direct_edits::preview(
                State(app.clone()),
                Json(serde_json::from_value(args).map_err(io)?),
            )
            .await?
            .0),
            "model_edits_save" => serde_json::to_value(
                direct_edits::persist(app, serde_json::from_value(args).map_err(io)?).await?,
            )
            .map_err(io),
            "model_changes_preview" => Ok(preview_changes(
                State(app.clone()),
                Json(serde_json::from_value(args).map_err(io)?),
            )
            .await?
            .0),
            "model_changes_save" => serde_json::to_value(
                persist_changes(app, serde_json::from_value(args).map_err(io)?).await?,
            )
            .map_err(io),
            "scope_preview" => Ok(scope_preview(
                State(app.clone()),
                Json(serde_json::from_value(args).map_err(io)?),
            )
            .await?
            .0),
            "proposal_create_scoped" => Ok(proposals::create(
                State(app.clone()),
                Json(serde_json::from_value(args).map_err(io)?),
            )
            .await?
            .0),
            "proposal_create" => Ok(chat(
                State(app.clone()),
                Json(serde_json::from_value(args).map_err(io)?),
            )
            .await?
            .0),
            "proposal_get" => {
                serde_json::to_value(job(State(app.clone()), Path(string("id"))).await?.0)
                    .map_err(io)
            }
            "proposal_apply" => {
                serde_json::to_value(accept(State(app.clone()), Path(string("id"))).await?.0)
                    .map_err(io)
            }
            "proposal_discard" => {
                let _ = refinements::discard(State(app.clone()), Path(string("id"))).await?;
                Ok(json!({"status":"discarded"}))
            }
            "refinement_create" => {
                serde_json::to_value(refinements::create(State(app.clone())).await?.0).map_err(io)
            }
            "refinement_list" => Ok(refinements::list(State(app.clone())).await?.0),
            "refinement_get" => serde_json::to_value(
                refinements::get(State(app.clone()), Path(string("id")))
                    .await?
                    .0,
            )
            .map_err(io),
            "history_list" => Ok(history(State(app.clone())).await?.0),
            "history_get" => serde_json::to_value(
                historical(State(app.clone()), Path(string("revision")))
                    .await?
                    .0,
            )
            .map_err(io),
            "browser_list" => {
                let mut bridge = app.bridge.lock().await;
                bridge.prune();
                Ok(
                    json!({"browsers":bridge.clients.iter().filter(|(_,c)|c.in_project(app)).map(|(id,c)|json!({"id":id,"project":c.project,"state":c.state})).collect::<Vec<_>>()}),
                )
            }
            _ => {
                if name != "browser_control" {
                    args["action"] = json!(name.strip_prefix("browser_").unwrap());
                }
                browser_call(app, args).await
            }
        }
    })
}

#[derive(Default)]
pub(crate) struct BridgeState {
    clients: BTreeMap<String, Browser>,
}
pub(crate) type Bridge = Arc<Mutex<BridgeState>>;
struct Browser {
    project: Option<String>,
    seen: Instant,
    state: Value,
    queue: VecDeque<Value>,
    pending: BTreeMap<String, oneshot::Sender<Value>>,
}
impl Browser {
    fn in_project(&self, app: &App) -> bool {
        projects::current_id(app).is_none_or(|id| self.project.as_deref() == Some(id))
    }
}
impl BridgeState {
    fn prune(&mut self) {
        self.clients
            .retain(|_, c| c.seen.elapsed() < Duration::from_secs(30));
    }
}
pub(crate) async fn register(State(app): State<App>) -> Result<Json<Value>> {
    let mut bridge = app.bridge.lock().await;
    bridge.prune();
    if bridge.clients.len() >= 32 {
        return Err(fail("browser_limit", "32 tabs maximum"));
    }
    let id = Uuid::new_v4().to_string();
    bridge.clients.insert(
        id.clone(),
        Browser {
            project: projects::current_id(&app).map(str::to_owned),
            seen: Instant::now(),
            state: json!({}),
            queue: VecDeque::new(),
            pending: BTreeMap::new(),
        },
    );
    Ok(Json(json!({"client":id})))
}
pub(crate) async fn unregister(
    State(app): State<App>,
    Path(id): Path<String>,
) -> Result<Json<Value>> {
    let mut bridge = app.bridge.lock().await;
    if let Some(browser) = bridge.clients.get(&id)
        && !browser.in_project(&app)
    {
        return Err(fail("browser_unavailable", ""));
    }
    bridge.clients.remove(&id);
    Ok(Json(json!({"ok":true})))
}
pub(crate) async fn poll(
    State(app): State<App>,
    Path(id): Path<String>,
    Json(state): Json<Value>,
) -> Result<Json<Value>> {
    let mut bridge = app.bridge.lock().await;
    bridge.prune();
    let client = bridge
        .clients
        .get_mut(&id)
        .ok_or_else(|| fail("browser_unavailable", "Register this tab again"))?;
    if !client.in_project(&app) {
        return Err(fail("browser_unavailable", ""));
    }
    client.seen = Instant::now();
    client.state = state;
    let commands: Vec<_> = client.queue.drain(..).collect();
    Ok(Json(json!({"commands":commands})))
}
#[derive(Deserialize)]
pub(crate) struct Ack {
    id: String,
    result: Value,
}
pub(crate) async fn ack(
    State(app): State<App>,
    Path(client): Path<String>,
    Json(input): Json<Ack>,
) -> Result<Json<Value>> {
    let mut bridge = app.bridge.lock().await;
    let browser = bridge
        .clients
        .get_mut(&client)
        .ok_or_else(|| fail("browser_unavailable", ""))?;
    if !browser.in_project(&app) {
        return Err(fail("browser_unavailable", ""));
    }
    let sender = browser
        .pending
        .remove(&input.id)
        .ok_or_else(|| fail("not_found", "Command expired or already acknowledged"))?;
    let _ = sender.send(input.result);
    Ok(Json(json!({"ok":true})))
}
async fn browser_call(app: &App, args: Value) -> Result<Value> {
    let (tx, rx) = oneshot::channel();
    let id = Uuid::new_v4().to_string();
    let client_id = {
        let mut bridge = app.bridge.lock().await;
        bridge.prune();
        let matches: Vec<_> = bridge
            .clients
            .iter()
            .filter(|(_, browser)| browser.in_project(app))
            .map(|(id, _)| id.clone())
            .collect();
        let client_id = if let Some(client) = args["client"].as_str() {
            client.to_string()
        } else {
            if matches.len() > 1 {
                return Err(fail(
                    "browser_ambiguous",
                    "Select a client from browser_list",
                ));
            }
            matches
                .first()
                .cloned()
                .ok_or_else(|| fail("browser_unavailable", "Open this project in a browser"))?
        };
        let browser = bridge
            .clients
            .get_mut(&client_id)
            .ok_or_else(|| fail("browser_unavailable", ""))?;
        if !browser.in_project(app) {
            return Err(fail("browser_unavailable", ""));
        }
        if browser.pending.len() >= 32 {
            return Err(fail("browser_busy", "32 pending commands maximum"));
        }
        browser.pending.insert(id.clone(), tx);
        browser.queue.push_back(json!({"id":id,"arguments":args}));
        client_id
    };
    let result = tokio::time::timeout(Duration::from_secs(15), rx).await;
    if let Some(browser) = app.bridge.lock().await.clients.get_mut(&client_id) {
        browser.pending.remove(&id);
        browser.queue.retain(|c| c["id"] != id);
    }
    let result = result
        .map_err(|_| {
            fail(
                "browser_timeout",
                "No acknowledgement; execution outcome is unknown. Inspect state before retrying.",
            )
        })?
        .map_err(|_| fail("browser_unavailable", ""))?;
    if result.get("error").is_some() {
        return Err(fail(
            "browser_error",
            result["error"].as_str().unwrap_or("Unknown browser error"),
        ));
    }
    Ok(result)
}

#[derive(Clone)]
pub struct Client {
    base: String,
    http: reqwest::Client,
    project: Option<String>,
}
impl Client {
    pub fn new(url: &str) -> std::result::Result<Self, String> {
        let parsed = reqwest::Url::parse(url).map_err(|e| e.to_string())?;
        if parsed.scheme() != "http"
            || !matches!(parsed.host_str(), Some("127.0.0.1" | "localhost"))
            || !parsed.username().is_empty()
            || parsed.password().is_some()
            || parsed.query().is_some()
            || parsed.fragment().is_some()
            || parsed.path() != "/"
        {
            return Err("Use a loopback HTTP server URL, e.g. http://127.0.0.1:3000".into());
        }
        let http = reqwest::Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(120))
            .build()
            .map_err(|e| e.to_string())?;
        Ok(Self {
            base: url.trim_end_matches('/').into(),
            project: None,
            http,
        })
    }
    pub fn with_project(mut self, project: Option<String>) -> Self {
        self.project = project;
        self
    }
    pub async fn call(&self, name: &str, mut args: Value) -> std::result::Result<Value, String> {
        if !name.starts_with("project_")
            && !name.starts_with("preferences_")
            && let Some(project) = &self.project
        {
            let object = args.as_object_mut().ok_or("Arguments must be an object")?;
            object.entry("project").or_insert(json!(project));
        }
        validate(name, &args)?;
        if operations::TOOLS.contains(&name) {
            let project = args.as_object_mut().unwrap().remove("project");
            let mut input = json!({"tool":name,"arguments":args});
            if let Some(project) = &project {
                input["project"] = project.clone();
            }
            let mut record = self.request("operation_start", input).await?;
            loop {
                match record["status"].as_str() {
                    Some("succeeded") => {
                        return record
                            .get("result")
                            .cloned()
                            .ok_or_else(|| "Operation returned no result".into());
                    }
                    Some("failed") => return Err(record["error"].to_string()),
                    Some("cancelled") => {
                        return Err(json!({"error":"operation_cancelled","detail":""}).to_string());
                    }
                    Some("queued" | "running") => {}
                    _ => return Err("Invalid background operation response".into()),
                }
                let id = record["id"]
                    .as_str()
                    .ok_or("Operation returned no ID")?
                    .to_string();
                tokio::time::sleep(Duration::from_millis(250)).await;
                let mut input = json!({"id":id});
                if let Some(project) = &project {
                    input["project"] = project.clone();
                }
                record = self.request("operation_get", input).await
                    .map_err(|e| format!("{e}. Operation {id} may still be running; inspect operation_get before retrying."))?;
            }
        }
        self.request(name, args).await
    }
    async fn request(&self, name: &str, args: Value) -> std::result::Result<Value, String> {
        let response = self
            .http
            .post(format!("{}/api/tools/call", self.base))
            .json(&json!({"name":name,"arguments":args}))
            .send()
            .await
            .map_err(|e| format!("Cannot reach SysGraf. Start sgf serve: {e}"))?;
        let status = response.status();
        let value: Value = response.json().await.map_err(|e| e.to_string())?;
        if !status.is_success() {
            return Err(value.to_string());
        }
        Ok(value)
    }
}

impl rmcp::ServerHandler for Client {
    fn get_info(&self) -> rmcp::model::ServerConfig {
        rmcp::model::ServerConfig::new(rmcp::model::ServerCapabilities::builder().enable_tools().build())
            .with_server_info(rmcp::model::Implementation::new("sysgraf",env!("CARGO_PKG_VERSION")))
            .with_instructions("SysGraf local domain modeling. Read workspace_get before edits; preview before model_save. Proposals require explicit proposal_apply. Browser tools require an open app tab.")
    }
    fn get_tool(&self, name: &str) -> Option<rmcp::model::Tool> {
        catalog()
            .into_iter()
            .find(|t| t["name"] == name)
            .and_then(|v| serde_json::from_value(v).ok())
    }
    async fn list_tools(
        &self,
        _: Option<rmcp::model::PaginatedRequestParams>,
        _: rmcp::service::RequestContext<rmcp::RoleServer>,
    ) -> std::result::Result<rmcp::model::ListToolsResult, rmcp::ErrorData> {
        Ok(rmcp::model::ListToolsResult {
            tools: catalog()
                .into_iter()
                .map(|v| serde_json::from_value(v).expect("catalog tool"))
                .collect(),
            ..Default::default()
        })
    }
    async fn call_tool(
        &self,
        request: rmcp::model::CallToolRequestParams,
        _: rmcp::service::RequestContext<rmcp::RoleServer>,
    ) -> std::result::Result<rmcp::model::CallToolResponse, rmcp::ErrorData> {
        let result = match self
            .call(
                &request.name,
                Value::Object(request.arguments.unwrap_or_default()),
            )
            .await
        {
            Ok(value) => rmcp::model::CallToolResult::structured(value),
            Err(error) => rmcp::model::CallToolResult::structured_error(json!({"error":error})),
        };
        Ok(result.into())
    }
}
pub async fn serve_mcp(client: Client) -> std::result::Result<(), String> {
    use rmcp::ServiceExt;
    client
        .serve(rmcp::transport::stdio())
        .await
        .map_err(|e| e.to_string())?
        .waiting()
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn concept_tools_accept_declarative_sketches_and_reject_malformed_shapes() {
        let sketch = json!({"title":{"en":"Tasks","ja":"タスク"},"elements":[
            {"id":"name","kind":"field","label":{"en":"Name","ja":"名前"}},
            {"id":"add","kind":"action","label":{"en":"Add"},"value":{"en":"<script>literal</script>"}}
        ]});
        let input = json!({"revision":"base","id":"screen","file":"screen.k","node":{
            "kind":"view","name":{"en":"Screen"},"description":{"en":"Preview"},
            "context":"tasks","intent":"","x":0,"y":0,"properties":{},"sketch":sketch
        }});
        for tool in ["concept_create_preview", "concept_create_save"] {
            assert!(
                validate(tool, &input).is_ok(),
                "{tool}: nonempty sketch rejected"
            );
            let mut legacy = input.clone();
            legacy["node"].as_object_mut().unwrap().remove("sketch");
            assert!(validate(tool, &legacy).is_ok());
            for count in [0, 32, 33] {
                let mut bounded = input.clone();
                bounded["node"]["sketch"]["elements"] = json!(
                    (0..count)
                        .map(|id| json!({"id":id.to_string(),"kind":"text","label":{"en":"Text"}}))
                        .collect::<Vec<_>>()
                );
                assert_eq!(validate(tool, &bounded).is_ok(), count <= 32);
            }
            for invalid in [
                json!("markup"),
                json!({}),
                json!({"title":{"en":"X"},"elements":{}}),
                json!({"title":{"en":"X"},"elements":[{"id":"x","kind":"script","label":{"en":"X"}}]}),
                json!({"title":{"en":"X"},"elements":[],"html":"<div>"}),
            ] {
                let mut malformed = input.clone();
                malformed["node"]["sketch"] = invalid;
                assert!(validate(tool, &malformed).is_err(), "{tool}: {malformed}");
            }
        }
    }
    fn app() -> App {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        App {
            model_worker: crate::tests::model_worker(),
            root,
            codex: PathBuf::from("codex"),
            process_timeout: Duration::from_secs(1),
            jobs: Default::default(),
            writes: Default::default(),
            bridge: Default::default(),
            projects: Default::default(),
            project_home: None,
            interview_jobs: Default::default(),
            specification_jobs: Default::default(),
            generation_jobs: Default::default(),
            generator: Default::default(),
            generation_slot: Default::default(),
            refinement_actions: Default::default(),
            model_cache: Default::default(),
            operations: Default::default(),
            model_timeout: Duration::from_secs(30),
            assistant: Default::default(),
        }
    }
    #[tokio::test]
    async fn refinement_tools_share_durable_project_scoped_history() {
        for (name, args, readonly) in [
            ("refinement_create", json!({}), false),
            ("refinement_list", json!({}), true),
            ("refinement_get", json!({"id":"example"}), true),
        ] {
            let tool = catalog()
                .into_iter()
                .find(|tool| tool["name"] == name)
                .expect("missing refinement tool");
            assert_eq!(tool["annotations"]["readOnlyHint"], readonly);
            assert!(validate(name, &args).is_ok());
        }
        assert!(validate("proposal_create_scoped", &json!({"conversation":"thread","scope":{"kind":"project","id":""},"revision":"current","prompt":"Follow up","locale":"ja-en"})).is_ok());
        let temp = tempfile::tempdir().unwrap();
        let mut app = app();
        app.root = temp.path().into();
        tokio::fs::create_dir(app.root.join("models"))
            .await
            .unwrap();
        let project = projects::create(
            &app,
            projects::ProjectInput {
                name: "Isolated".into(),
                description: String::new(),
            },
        )
        .await
        .unwrap();
        let record = dispatch(&app, "refinement_create", json!({"project":project.id}))
            .await
            .unwrap();
        assert_eq!(record["project"], project.id);
        let restored = dispatch(
            &app,
            "refinement_get",
            json!({"project":project.id,"id":record["id"]}),
        )
        .await
        .unwrap();
        assert_eq!(restored, record);
        let list = dispatch(&app, "refinement_list", json!({})).await.unwrap();
        assert_eq!(list["conversations"], json!([]));
        assert!(
            dispatch(&app, "refinement_get", json!({"id":record["id"]}))
                .await
                .is_err()
        );
        let scoped = projects::resolve(&app, &project.id).await.unwrap();
        let id = Uuid::new_v4().to_string();
        proposal_records::save(
            &scoped,
            &Job {
                id: id.clone(),
                status: "ready".into(),
                summary: "Proposal".into(),
                ..Default::default()
            },
        )
        .await
        .unwrap();
        assert!(
            dispatch(&app, "proposal_discard", json!({"id":id}))
                .await
                .is_err()
        );
        dispatch(
            &app,
            "proposal_discard",
            json!({"project":project.id,"id":id}),
        )
        .await
        .unwrap();
        assert_eq!(
            proposal_records::get(&scoped, &id).await.unwrap().status,
            "discarded"
        );
    }

    #[tokio::test]
    async fn generator_profiles_are_discoverable_without_loading_a_project() {
        let tool = catalog()
            .into_iter()
            .find(|item| item["name"] == "generation_profiles")
            .expect("profile discovery must be available to CLI, MCP and WebMCP");
        assert_eq!(tool["annotations"]["readOnlyHint"], true);
        assert_eq!(tool["annotations"]["openWorldHint"], false);
        assert!(validate("generation_profiles", &json!({})).is_ok());
        assert!(validate("generation_profiles", &json!({"install":"untrusted"})).is_err());
        let temp = tempfile::tempdir().unwrap();
        let mut app = app();
        app.root = temp.path().into();
        let discovered = dispatch(&app, "generation_profiles", json!({}))
            .await
            .unwrap();
        let expected =
            serde_json::to_value(crate::generator_profiles::Registry::builtin().catalog()).unwrap();
        assert_eq!(discovered["profiles"], expected);
        assert_eq!(
            dispatch(
                &app,
                "generation_profiles",
                json!({"project":"not-created"})
            )
            .await
            .unwrap(),
            discovered
        );
        let start = catalog()
            .into_iter()
            .find(|item| item["name"] == "generation_start")
            .unwrap();
        assert_eq!(
            start["inputSchema"]["properties"]["generator"]["enum"],
            json!(
                discovered["profiles"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|p| p["id"].clone())
                    .collect::<Vec<_>>()
            )
        );
        assert_eq!(std::fs::read_dir(temp.path()).unwrap().count(), 0);
    }

    #[tokio::test]
    async fn generation_tools_are_discoverable_and_dispatch_project_scoped_jobs() {
        for (name, args, readonly) in [
            (
                "generation_start",
                json!({"specification":"spec", "artifact_hash":"hash", "generator":"rust-harm-v1"}),
                false,
            ),
            ("generation_list", json!({}), true),
            ("generation_get", json!({"id":"job"}), true),
            ("generation_bundle", json!({"id":"job"}), true),
            (
                "generation_review",
                json!({"id":"job","artifact_hash":"hash"}),
                false,
            ),
            (
                "generation_export",
                json!({"id":"job","artifact_hash":"hash","format":"tar"}),
                true,
            ),
        ] {
            let tool = catalog()
                .into_iter()
                .find(|tool| tool["name"] == name)
                .expect("missing generation tool");
            assert_eq!(tool["annotations"]["readOnlyHint"], readonly);
            assert_eq!(
                tool["annotations"]["openWorldHint"],
                name == "generation_start"
            );
            assert!(validate(name, &args).is_ok());
        }
        assert!(validate("generation_start", &json!({})).is_err());
        assert!(validate("generation_get", &json!({"id":42})).is_err());
        let temp = tempfile::tempdir().unwrap();
        let mut app = app();
        app.root = temp.path().into();
        tokio::fs::create_dir(app.root.join("models"))
            .await
            .unwrap();
        assert_eq!(
            dispatch(&app, "generation_list", json!({})).await.unwrap(),
            json!({"generations":[]})
        );
        assert_eq!(
            dispatch(
                &app,
                "generation_get",
                json!({"id":Uuid::new_v4().to_string()})
            )
            .await
            .unwrap_err()
            .0,
            StatusCode::NOT_FOUND
        );
    }

    #[tokio::test]
    async fn specification_tools_are_discoverable_and_dispatch_project_scoped_jobs() {
        for (name, args, readonly) in [
            ("specification_start", json!({"revision":"current"}), false),
            ("specification_list", json!({}), true),
            ("specification_get", json!({"id":"example"}), true),
            ("specification_bundle", json!({"id":"example"}), true),
            (
                "specification_review",
                json!({"id":"example","artifact_hash":"hash"}),
                false,
            ),
            (
                "specification_export",
                json!({"id":"example","format":"markdown","locale":"ja-en"}),
                true,
            ),
        ] {
            let tool = catalog()
                .into_iter()
                .find(|tool| tool["name"] == name)
                .expect("missing specification tool");
            assert_eq!(tool["annotations"]["readOnlyHint"], readonly);
            assert_eq!(
                tool["annotations"]["openWorldHint"],
                name == "specification_start"
            );
            assert!(validate(name, &args).is_ok());
        }
        assert!(validate("specification_start", &json!({})).is_err());
        assert!(validate("specification_get", &json!({"id":42})).is_err());
        let temp = tempfile::tempdir().unwrap();
        let mut app = app();
        app.root = temp.path().into();
        tokio::fs::create_dir(app.root.join("models"))
            .await
            .unwrap();
        let result = dispatch(&app, "specification_list", json!({}))
            .await
            .unwrap();
        assert_eq!(result, json!({"specifications":[]}));
        let error = dispatch(
            &app,
            "specification_get",
            json!({"id":Uuid::new_v4().to_string()}),
        )
        .await
        .unwrap_err();
        assert_eq!(error.0, StatusCode::NOT_FOUND);
    }
    #[tokio::test]
    async fn departing_tabs_release_registration_capacity() {
        use tower::ServiceExt;
        let app = app();
        for _ in 0..40 {
            let id = register(State(app.clone())).await.unwrap().0["client"]
                .as_str()
                .unwrap()
                .to_owned();
            let response = crate::router(app.clone())
                .oneshot(
                    axum::http::Request::builder()
                        .method("POST")
                        .uri(format!("/api/browser/{id}/unregister"))
                        .header("host", "localhost")
                        .body(axum::body::Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::OK);
            assert!(!app.bridge.lock().await.clients.contains_key(&id));
        }
    }
    #[tokio::test]
    async fn bridge_requires_live_unambiguous_client_and_acknowledges_real_result() {
        let app = app();
        assert_eq!(
            dispatch(&app, "browser_state", json!({}))
                .await
                .unwrap_err()
                .1,
            "browser_unavailable"
        );
        let a = register(State(app.clone())).await.unwrap().0["client"]
            .as_str()
            .unwrap()
            .to_string();
        let _b = register(State(app.clone())).await.unwrap();
        assert_eq!(
            dispatch(&app, "browser_state", json!({}))
                .await
                .unwrap_err()
                .1,
            "browser_ambiguous"
        );
        let task_app = app.clone();
        let client = a.clone();
        let task = tokio::spawn(async move {
            dispatch(&task_app, "browser_state", json!({"client":client})).await
        });
        let commands = loop {
            let result = poll(
                State(app.clone()),
                Path(a.clone()),
                Json(json!({"locale":"ja-en"})),
            )
            .await
            .unwrap()
            .0;
            if !result["commands"].as_array().unwrap().is_empty() {
                break result["commands"].clone();
            }
            tokio::task::yield_now().await;
        };
        let id = commands[0]["id"].as_str().unwrap().to_string();
        assert_eq!(commands[0]["arguments"]["action"], "state");
        let _ = ack(
            State(app.clone()),
            Path(a.clone()),
            Json(Ack {
                id: id.clone(),
                result: json!({"locale":"ja-en"}),
            }),
        )
        .await
        .unwrap();
        assert_eq!(task.await.unwrap().unwrap()["locale"], "ja-en");
        assert!(
            ack(
                State(app.clone()),
                Path(a.clone()),
                Json(Ack {
                    id,
                    result: json!({})
                })
            )
            .await
            .is_err()
        );
        app.bridge.lock().await.clients.get_mut(&a).unwrap().seen =
            Instant::now() - Duration::from_secs(31);
        assert!(poll(State(app), Path(a), Json(json!({}))).await.is_err());
    }
    #[test]
    fn scoped_tool_catalog_validates_focus_and_optional_drafts() {
        assert!(
            validate(
                "scope_preview",
                &json!({"kind":"intent","id":"sign_in","revision":"base"})
            )
            .is_ok()
        );
        assert!(validate("proposal_create_scoped",&json!({"scope":{"kind":"intent","id":"sign_in"},"revision":"base","prompt":"Refine","locale":"ja-en","drafts":{"new.k":"model: Project {}","old.k":null}})).is_ok());
        for scope in [
            json!({"kind":"unknown","id":"x"}),
            json!({"kind":"intent"}),
            json!({"kind":"node","id":"x","typo":true}),
        ] {
            assert!(
                validate(
                    "proposal_create_scoped",
                    &json!({"scope":scope,"revision":"base","prompt":"Refine","locale":"en"})
                )
                .is_err()
            );
        }
    }
    #[test]
    fn direct_edit_tools_accept_only_explicit_exclusive_removal() {
        for name in ["model_edits_preview", "model_edits_save"] {
            assert!(validate(name, &json!({"revision":"base","edits":[{"path":["nodes","screen","sketch"],"remove":true}]})).is_ok());
            for edit in [
                json!({"path":["nodes","screen","sketch"],"remove":false}),
                json!({"path":["nodes","screen","sketch"],"remove":true,"value":null}),
                json!({"path":["nodes","screen","sketch"],"remove":"true"}),
            ] {
                assert!(validate(name, &json!({"revision":"base","edits":[edit]})).is_err());
            }
        }
    }
    #[test]
    fn direct_edit_tools_validate_paths_values_and_batch_limits() {
        for name in ["model_edits_preview", "model_edits_save"] {
            assert!(validate(name, &json!({"revision":"base","edits":[{"path":["nodes","n","name","ja"],"value":"日本語"}]})).is_ok());
            assert!(validate(name, &json!({"revision":"base","edits":[{"path":["nodes","n"],"value":{"name":{"en":"New"}}}]})).is_ok());
            let complete_sketch: Vec<Value> = (0..32).flat_map(|index| ["label","value"].into_iter().flat_map(move |key| ["en","ja"].into_iter().map(move |lang| json!({"path":["nodes","screen","sketch","elements",index.to_string(),key,lang],"value":"Updated"})))).collect();
            assert!(validate(name, &json!({"revision":"base","edits":complete_sketch})).is_ok());
            for edits in [
                json!([]),
                json!({}),
                json!([{"path":[],"value":1}]),
                json!([{"path":[1],"value":1}]),
                json!([{"path":["name"]}]),
                json!([{"path":["name"],"value":"Name","typo":true}]),
                json!(vec![json!({"path":["name"],"value":"x"}); 257]),
            ] {
                assert!(
                    validate(name, &json!({"revision":"base","edits":edits})).is_err(),
                    "{edits}"
                );
            }
        }
    }
    #[test]
    fn batch_tool_arguments_validate_nullable_source_maps() {
        for name in ["model_changes_preview", "model_changes_save"] {
            assert!(
                validate(
                    name,
                    &json!({"revision":"base", "changes":{"a.k":"source", "b.k":null}})
                )
                .is_ok()
            );
            for args in [
                json!({"revision":"base", "changes":{"a.k":42}}),
                json!({"revision":"base", "changes":[]}),
                json!({"revision":"base", "changes":null}),
                json!({"revision":"base"}),
                json!({"revision":"base", "changes":{}, "typo":true}),
            ] {
                assert!(validate(name, &args).is_err(), "{name}: {args}");
            }
        }
    }
    #[tokio::test]
    async fn tool_dispatch_uses_revision_validation_and_proposal_state_rules() {
        let app = app();
        let before = dispatch(&app, "workspace_get", json!({})).await.unwrap();
        assert!(before["model"]["nodes"].as_object().unwrap().len() > 10);
        assert_eq!(
            dispatch(
                &app,
                "model_preview",
                json!({"file":"identity.k","source":"invalid","revision":before["revision"]})
            )
            .await
            .unwrap_err()
            .1,
            "invalid_kcl"
        );
        assert_eq!(
            dispatch(
                &app,
                "model_save",
                json!({"file":"identity.k","source":"invalid","revision":"stale"})
            )
            .await
            .unwrap_err()
            .1,
            "conflict"
        );
        assert_eq!(
            dispatch(&app, "proposal_get", json!({"id":"missing"}))
                .await
                .unwrap_err()
                .1,
            "not_found"
        );
        assert!(
            dispatch(&app, "history_get", json!({"revision":"../secret"}))
                .await
                .is_err()
        );
        assert_eq!(
            dispatch(&app, "unknown", json!({})).await.unwrap_err().1,
            "invalid_arguments"
        );
        assert_eq!(
            dispatch(&app, "workspace_get", json!({})).await.unwrap()["revision"],
            before["revision"]
        );
    }
    #[tokio::test]
    async fn project_scoped_browser_commands_cannot_target_another_project() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = app();
        app.root = dir.path().into();
        let a = projects::create(
            &app,
            projects::ProjectInput {
                name: "A".into(),
                description: String::new(),
            },
        )
        .await
        .unwrap();
        let b = projects::create(
            &app,
            projects::ProjectInput {
                name: "B".into(),
                description: String::new(),
            },
        )
        .await
        .unwrap();
        let first = register(State(projects::resolve(&app, &a.id).await.unwrap()))
            .await
            .unwrap()
            .0["client"]
            .as_str()
            .unwrap()
            .to_string();
        let second = register(State(projects::resolve(&app, &b.id).await.unwrap()))
            .await
            .unwrap()
            .0["client"]
            .as_str()
            .unwrap()
            .to_string();
        let listing = dispatch(&app, "browser_list", json!({"project":a.id}))
            .await
            .unwrap();
        assert_eq!(listing["browsers"].as_array().unwrap().len(), 1);
        assert_eq!(listing["browsers"][0]["id"], first);
        assert_eq!(
            dispatch(
                &app,
                "browser_state",
                json!({"project":a.id,"client":second})
            )
            .await
            .unwrap_err()
            .1,
            "browser_unavailable"
        );
    }
}

#[cfg(test)]
mod assistant_tests {
    use crate::providers::*;
    use serde_json::json;
    #[tokio::test]
    async fn automation_exposes_preferences_and_engine_selection_without_executable_inputs() {
        let root = tempfile::tempdir().unwrap();
        let mut app = crate::tests::app();
        app.root = root.path().into();
        let catalog = crate::automation::catalog();
        for name in [
            "preferences_get",
            "preferences_set",
            "browser_preferences_open",
            "browser_preferences_close",
            "browser_assistant_engine",
        ] {
            assert!(
                catalog.iter().any(|tool| tool["name"] == name),
                "Missing {name}"
            );
        }
        let before = crate::automation::dispatch(&app, "preferences_get", json!({}))
            .await
            .unwrap();
        let changed = crate::automation::dispatch(
            &app,
            "preferences_set",
            json!({"engine":"agy","revision":before["revision"]}),
        )
        .await
        .unwrap();
        assert_eq!(changed["engine"], "agy");
        assert!(
            crate::automation::dispatch(
                &app,
                "preferences_set",
                json!({"engine":"/bin/sh","revision":changed["revision"]})
            )
            .await
            .is_err()
        );
        let captured = capture(&app, None).await.unwrap();
        crate::automation::dispatch(
            &app,
            "preferences_set",
            json!({"engine":"claude","revision":changed["revision"]}),
        )
        .await
        .unwrap();
        assert_eq!(
            capture(&captured, None).await.unwrap().assistant.captured,
            Some(Engine::Agy)
        );
        assert_eq!(
            capture(&app, None).await.unwrap().assistant.captured,
            Some(Engine::Claude)
        );
    }
}
