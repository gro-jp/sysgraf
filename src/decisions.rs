use crate::*;

pub(crate) fn reference(id: &str) -> Option<(&str, usize)> {
    let (interview, number) = id.strip_prefix("ADR-")?.rsplit_once('-')?;
    let uuid = Uuid::parse_str(interview).ok()?;
    let index: usize = number.parse().ok()?;
    (uuid.to_string() == interview && index > 0 && format!("{index:04}") == number)
        .then(|| (interview, index - 1))
}

/// Resolve only linked records. Atomic interview writes preserve earlier answers;
/// this read does not acquire the writes lock or recover/mutate interview jobs.
pub(crate) async fn linked(app: &App, model: &Value) -> Result<Vec<Value>> {
    let ids: std::collections::BTreeSet<_> = model["behaviors"]
        .as_object()
        .into_iter()
        .flat_map(|cases| cases.values())
        .flat_map(|case| case["decision_ids"].as_array().into_iter().flatten())
        .filter_map(Value::as_str)
        .collect();
    let mut sessions = BTreeMap::new();
    let mut resolved = Vec::new();
    for id in ids {
        let invalid = || fail("invalid_decision_reference", id);
        let (session_id, index) = reference(id).ok_or_else(invalid)?;
        if !sessions.contains_key(session_id) {
            let session = interviews::read(app, session_id)
                .await
                .map_err(|_| invalid())?;
            if session.id != session_id {
                return Err(invalid());
            }
            sessions.insert(session_id, records(&session));
        }
        let record = sessions[session_id].get(index).ok_or_else(invalid)?;
        if record["id"] != id {
            return Err(invalid());
        }
        resolved.push(record.clone());
    }
    Ok(resolved)
}

pub(crate) async fn linked_for_cases(
    app: &App,
    model: &Value,
    ids: &[String],
) -> Result<Vec<Value>> {
    let cases: BTreeMap<_, _> = ids
        .iter()
        .filter_map(|id| model["behaviors"].get(id).map(|case| (id, case)))
        .collect();
    linked(app, &json!({"behaviors":cases})).await
}

pub(crate) fn records(session: &interviews::Interview) -> Vec<Value> {
    session.answers.iter().enumerate().map(|(index, answer)| {
        let id=format!("ADR-{}-{:04}",session.id,index+1);
        let selected=answer.option.as_ref().and_then(|id|answer.question.options.iter().find(|choice|&choice.id==id));
        json!({
            "id":id,"status":"accepted","interview_id":session.id,"answer_index":index,
            "story":session.story,"question":answer.question.text,"alternatives":answer.question.options,
            "selected":{"option_id":answer.option,"answer":answer.answer,
                "option_label":selected.map(|choice|&choice.label),"option_tradeoff":selected.map(|choice|&choice.reason)},
            "user_rationale":null,"consequences":null,
            "behavior_seed":{"decision_id":id,"story":session.story,"selected_answer":answer.answer,"status":"needs_specification"}
        })
    }).collect()
}
pub(crate) async fn list(app: &App) -> Result<Vec<Value>> {
    let mut decisions = Vec::new();
    for item in interviews::list(app).await? {
        let session = interviews::get(app, item["id"].as_str().unwrap()).await?;
        decisions.extend(records(&session));
    }
    Ok(decisions)
}
/// Caller must hold the project writes lock to capture source and decisions together.
pub(crate) async fn capture_unlocked(app: &App) -> Result<Vec<Value>> {
    Ok(interviews::capture_unlocked(app)
        .await?
        .iter()
        .flat_map(records)
        .collect())
}
fn localized(value: &Value, locale: &str) -> String {
    locale
        .split('-')
        .filter_map(|lang| value[lang].as_str())
        .collect::<Vec<_>>()
        .join(" / ")
}
fn markdown(decisions: &[Value], locale: &str) -> String {
    let ja = locale.starts_with("ja");
    let mut out = if ja {
        "# プロジェクトの意思決定\n\n"
    } else {
        "# Project decisions\n\n"
    }
    .to_owned();
    for d in decisions {
        out.push_str(&format!(
            "## {} — {}\n\n",
            d["id"].as_str().unwrap(),
            localized(&d["question"], locale)
        ));
        let labels = if ja {
            [
                "ストーリー",
                "決定",
                "選択肢とトレードオフ",
                "おすすめ",
                "選択済み",
                "出典",
                "ユーザー自身の理由や結果・影響は別途記録されていません。この意思決定は振る舞いの期待を検討する根拠であり、テストの実行結果ではありません。",
            ]
        } else {
            [
                "Story",
                "Decision",
                "Alternatives and tradeoffs",
                "Recommended",
                "Selected",
                "Source",
                "No separate user rationale or consequences were recorded. This decision is evidence for reviewing behavior expectations, not a test result.",
            ]
        };
        out.push_str(&format!(
            "**{}:** {}\n\n**{}:** {}\n\n### {}\n\n",
            labels[0],
            d["story"].as_str().unwrap(),
            labels[1],
            d["selected"]["answer"].as_str().unwrap(),
            labels[2]
        ));
        for option in d["alternatives"].as_array().unwrap() {
            let mut markers = vec![];
            if option["recommended"] == true {
                markers.push(labels[3]);
            }
            if option["id"] == d["selected"]["option_id"] {
                markers.push(labels[4]);
            }
            out.push_str(&format!(
                "- {}{}: {}\n",
                localized(&option["label"], locale),
                if markers.is_empty() {
                    String::new()
                } else {
                    format!(" ({})", markers.join(", "))
                },
                localized(&option["reason"], locale)
            ));
        }
        out.push_str(&format!(
            "\n{}\n\n{}: {} / {}\n\n",
            labels[6],
            labels[5],
            d["interview_id"].as_str().unwrap(),
            d["id"].as_str().unwrap()
        ));
    }
    out
}
pub(crate) async fn export(app: &App, args: &Value) -> Result<Value> {
    let locale = args["locale"].as_str().unwrap_or("en");
    if !["en", "ja", "en-ja", "ja-en"].contains(&locale) {
        return Err(fail("invalid_arguments", "locale"));
    }
    let format = args["format"].as_str().unwrap_or("markdown");
    let mut decisions = list(app).await?;
    if let Some(id) = args["id"].as_str() {
        decisions.retain(|decision| decision["id"] == id);
        if decisions.is_empty() {
            return Err(fail("not_found", ""));
        }
    }
    let (file, mime, content) = match format {
        "markdown" => (
            "project-decisions.md",
            "text/markdown",
            markdown(&decisions, locale),
        ),
        "json" => (
            "project-decisions.json",
            "application/json",
            serde_json::to_string_pretty(&decisions).map_err(io)?,
        ),
        _ => return Err(fail("invalid_arguments", "format")),
    };
    Ok(json!({"file":file,"mime":mime,"content":content}))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn session() -> interviews::Interview {
        serde_json::from_value(json!({
            "id":"81fe84a7-4db1-4aa3-a5f3-83de4de874f1","story":"As a patient, book a visit.","locale":"en-ja",
            "status":"question","version":3,"created_at":100,"question":null,
            "answers":[{"question":{"text":{"en":"Who books?","ja":"誰が予約しますか？"},"options":[
                {"id":"patient","label":{"en":"Patient","ja":"患者"},"reason":{"en":"Direct ownership","ja":"本人が管理"},"recommended":true},
                {"id":"staff","label":{"en":"Staff","ja":"スタッフ"},"reason":{"en":"Assisted booking","ja":"代理予約"},"recommended":false}
            ]},"answer":"Staff / スタッフ","option":"staff"}],
            "file":"story.k","source":"","summary":{"en":"","ja":""},"revision":"","model":null,"error":"","detail":""
        })).unwrap()
    }
    #[test]
    fn decisions_preserve_every_alternative_and_the_actual_choice() {
        let session = session();
        let decisions = records(&session);
        assert_eq!(decisions.len(), 1);
        let d = &decisions[0];
        assert_eq!(d["id"], "ADR-81fe84a7-4db1-4aa3-a5f3-83de4de874f1-0001");
        assert_eq!(d["alternatives"].as_array().unwrap().len(), 2);
        assert_eq!(d["selected"]["option_id"], "staff");
        assert_eq!(d["selected"]["option_tradeoff"]["en"], "Assisted booking");
        assert!(d["user_rationale"].is_null());
        assert_eq!(d["behavior_seed"]["decision_id"], d["id"]);
        assert_eq!(d["behavior_seed"]["status"], "needs_specification");
        let restored: interviews::Interview =
            serde_json::from_value(serde_json::to_value(&session).unwrap()).unwrap();
        assert_eq!(records(&restored), decisions);
    }
    #[test]
    fn custom_answers_do_not_invent_an_option_or_rationale() {
        let mut session = session();
        session.answers[0].option = None;
        session.answers[0].answer = "Patient, assisted by a guardian when needed.".into();
        let decisions = records(&session);
        assert_eq!(decisions.len(), 1);
        assert!(decisions[0]["selected"]["option_id"].is_null());
        assert!(decisions[0]["selected"]["option_tradeoff"].is_null());
        assert_eq!(
            decisions[0]["selected"]["answer"],
            session.answers[0].answer
        );
        assert_eq!(decisions[0]["alternatives"].as_array().unwrap().len(), 2);
    }
    #[test]
    fn markdown_exports_all_alternatives_in_the_requested_language_order() {
        let data = records(&session());
        let document = markdown(&data, "ja-en");
        assert!(document.contains("ADR-81fe84a7"));
        assert!(
            document.find("誰が予約しますか？").unwrap() < document.find("Who books?").unwrap()
        );
        assert!(document.contains("Direct ownership"));
        assert!(document.contains("Assisted booking"));
        assert!(document.contains("Staff / スタッフ"));
        assert!(!markdown(&data, "en").contains("still need formulation"));
        assert!(!document.contains("振る舞い仕様は未策定です"));
    }

    fn saved_interview(app: &App, interview: &interviews::Interview) -> PathBuf {
        let directory = app.root.join(".sysgraf/interviews");
        std::fs::create_dir_all(&directory).unwrap();
        let path = directory.join(format!("{}.json", interview.id));
        std::fs::write(&path, serde_json::to_vec(interview).unwrap()).unwrap();
        path
    }

    #[tokio::test]
    async fn empty_decision_exports_have_defaults_without_creating_storage() {
        let temp = tempfile::tempdir().unwrap();
        let mut app = crate::tests::app();
        app.root = temp.path().into();
        let document = automation::dispatch(&app, "decision_export", json!({}))
            .await
            .unwrap();
        assert_eq!(document["file"], "project-decisions.md");
        assert_eq!(document["mime"], "text/markdown");
        assert_eq!(document["content"], "# Project decisions\n\n");
        let data = automation::dispatch(&app, "decision_export", json!({"format":"json"}))
            .await
            .unwrap();
        assert_eq!(data["file"], "project-decisions.json");
        assert_eq!(data["mime"], "application/json");
        assert_eq!(data["content"], "[]");
        assert!(!app.root.join(".sysgraf").exists());
    }

    #[tokio::test]
    async fn decision_exports_preserve_complete_answers_filter_and_language_order() {
        let temp = tempfile::tempdir().unwrap();
        let mut app = crate::tests::app();
        app.root = temp.path().into();
        let mut interview = session();
        let mut custom = interview.answers[0].clone();
        custom.option = None;
        custom.answer = "A guardian assists when needed.".into();
        interview.answers.push(custom);
        let path = saved_interview(&app, &interview);
        let original = std::fs::read(&path).unwrap();
        let expected = records(&interview);
        let question = serde_json::to_value(&interview.answers[0].question).unwrap();
        let listed = automation::dispatch(&app, "decision_list", json!({}))
            .await
            .unwrap();
        assert_eq!(listed["decisions"], json!(expected));
        let data = automation::dispatch(&app, "decision_export", json!({"format":"json"}))
            .await
            .unwrap();
        assert_eq!(
            serde_json::from_str::<Value>(data["content"].as_str().unwrap()).unwrap(),
            json!(expected)
        );
        for locale in ["en", "ja", "en-ja", "ja-en"] {
            let document = automation::dispatch(
                &app,
                "decision_export",
                json!({"id":expected[0]["id"],"locale":locale}),
            )
            .await
            .unwrap();
            let text = document["content"].as_str().unwrap();
            assert!(text.contains(expected[0]["id"].as_str().unwrap()));
            assert!(!text.contains(expected[1]["id"].as_str().unwrap()));
            assert!(!text.contains("A guardian assists when needed."));
            for language in locale.split('-') {
                assert!(text.contains(question["text"][language].as_str().unwrap()));
                for option in question["options"].as_array().unwrap() {
                    assert!(text.contains(option["label"][language].as_str().unwrap()));
                    assert!(text.contains(option["reason"][language].as_str().unwrap()));
                }
            }
            assert!(text.contains("Staff / スタッフ"));
            let (selected, recommended, selected_marker, recommended_marker) = match locale {
                "en" => ("Staff", "Patient", "Selected", "Recommended"),
                "ja" => ("スタッフ", "患者", "選択済み", "おすすめ"),
                "en-ja" => (
                    "Staff / スタッフ",
                    "Patient / 患者",
                    "Selected",
                    "Recommended",
                ),
                "ja-en" => ("スタッフ / Staff", "患者 / Patient", "選択済み", "おすすめ"),
                _ => unreachable!(),
            };
            assert!(text.contains(&format!("- {selected} ({selected_marker}): ")));
            assert!(text.contains(&format!("- {recommended} ({recommended_marker}): ")));
            if locale.contains('-') {
                let english = text.find("Who books?").unwrap();
                let japanese = text.find("誰が予約しますか？").unwrap();
                assert_eq!(japanese < english, locale == "ja-en");
            }
        }
        let custom = export(&app, &json!({"id":expected[1]["id"],"format":"json"}))
            .await
            .unwrap();
        assert_eq!(
            serde_json::from_str::<Value>(custom["content"].as_str().unwrap()).unwrap(),
            json!([expected[1]])
        );
        assert_eq!(std::fs::read(path).unwrap(), original);
    }

    #[tokio::test]
    async fn decision_export_errors_preserve_records_and_project_isolation() {
        let temp = tempfile::tempdir().unwrap();
        let mut app = crate::tests::app();
        app.root = temp.path().into();
        let interview = session();
        let path = saved_interview(&app, &interview);
        let original = std::fs::read(&path).unwrap();
        for arguments in [json!({"locale":"fr"}), json!({"format":"html"})] {
            assert_eq!(
                export(&app, &arguments).await.unwrap_err().1,
                "invalid_arguments"
            );
            assert_eq!(
                automation::dispatch(&app, "decision_export", arguments)
                    .await
                    .unwrap_err()
                    .1,
                "invalid_arguments"
            );
        }
        let missing = json!({"id":"ADR-81fe84a7-4db1-4aa3-a5f3-83de4de874f1-9999"});
        assert_eq!(export(&app, &missing).await.unwrap_err().1, "not_found");
        let other_root = tempfile::tempdir().unwrap();
        let mut other = app.clone();
        other.root = other_root.path().into();
        let id = records(&interview)[0]["id"].clone();
        assert_eq!(
            automation::dispatch(&other, "decision_export", json!({"id":id}))
                .await
                .unwrap_err()
                .1,
            "not_found"
        );
        assert_eq!(std::fs::read(path).unwrap(), original);
        assert!(!other.root.join(".sysgraf").exists());
    }

    #[tokio::test]
    async fn corrupt_interview_prevents_partial_decision_exports_without_rewriting_it() {
        let temp = tempfile::tempdir().unwrap();
        let mut app = crate::tests::app();
        app.root = temp.path().into();
        saved_interview(&app, &session());
        let path = app
            .root
            .join(".sysgraf/interviews/8b1efb08-bd27-4a99-b0d6-2e5cb45684d9.json");
        std::fs::write(&path, b"{invalid").unwrap();
        assert_eq!(list(&app).await.unwrap_err().1, "io");
        assert_eq!(
            automation::dispatch(&app, "decision_export", json!({"format":"json"}))
                .await
                .unwrap_err()
                .1,
            "io"
        );
        assert_eq!(std::fs::read(path).unwrap(), b"{invalid");
    }
    #[tokio::test]
    async fn case_decisions_are_project_local_and_rechecked_on_cache_hits() {
        let temp = tempfile::tempdir().unwrap();
        let mut app = crate::tests::app();
        app.root = temp.path().into();
        let session = session();
        let record = records(&session).remove(0);
        let id = record["id"].as_str().unwrap();
        let dir = app.root.join(".sysgraf/interviews");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(format!("{}.json", session.id));
        std::fs::write(&path, serde_json::to_vec(&session).unwrap()).unwrap();
        let files = BTreeMap::from([
            (
                "workspace.k".into(),
                include_str!("../docs/examples/task-scenario.k").into(),
            ),
            (
                "cases.k".into(),
                format!(
                    "{}\nmodel: Project {{behaviors: {{add_task: {{decision_ids: [\"{}\"]}}}}}}",
                    include_str!("../docs/examples/task-behaviors.k"),
                    id
                ),
            ),
        ]);
        let model = compile(&app, &files).await.unwrap();
        let mut scoped = model.clone();
        scoped["behaviors"]["empty_title"]["decision_ids"] =
            json!(["ADR-81fe84a7-4db1-4aa3-a5f3-83de4de874f1-0002"]);
        assert_eq!(
            linked_for_cases(&app, &scoped, &["add_task".into()])
                .await
                .unwrap(),
            vec![record.clone()]
        );
        assert!(
            linked_for_cases(&app, &scoped, &[])
                .await
                .unwrap()
                .is_empty()
        );
        assert!(
            linked_for_cases(&app, &scoped, &["empty_title".into()])
                .await
                .is_err()
        );

        assert_eq!(model["behaviors"]["add_task"]["decision_ids"], json!([id]));
        use std::os::unix::fs::PermissionsExt;
        let provider = app.root.join("provider.py");
        std::fs::write(
            &provider,
            r#"#!/usr/bin/env python3
import json,sys
prompt=sys.stdin.read()
evidence=json.loads(prompt.split('LINKED DECISIONS:\n',1)[1].split('\n\nCURRENT KCL FILES:',1)[0])
assert evidence[0]['selected']['option_id']=='staff'
assert evidence[0]['alternatives'][0]['recommended'] is True
files=json.loads(prompt.split('CURRENT KCL FILES:\n',1)[1])
json.dump({'kcl':files['cases.k'],'summary':'Preserved decision'},open('response.json','w'))
"#,
        )
        .unwrap();
        std::fs::set_permissions(&provider, std::fs::Permissions::from_mode(0o700)).unwrap();
        app.codex = provider;
        let input = Chat {
            file: "cases.k".into(),
            source: files["cases.k"].clone(),
            revision: revision(&files),
            prompt: "Keep this decision".into(),
            locale: "en".into(),
        };
        run_codex(&app, &input, &files).await.unwrap();
        std::fs::remove_file(&path).unwrap();
        assert_eq!(
            compile(&app, &files).await.unwrap_err().1,
            "invalid_decision_reference"
        );
        std::fs::write(&path, serde_json::to_vec(&session).unwrap()).unwrap();
        compile(&app, &files).await.unwrap();
        let other = tempfile::tempdir().unwrap();
        let mut other_app = app.clone();
        other_app.root = other.path().into();
        assert_eq!(
            compile(&other_app, &files).await.unwrap_err().1,
            "invalid_decision_reference"
        );
        let mut unanswered = session.clone();
        unanswered.answers.clear();
        std::fs::write(path, serde_json::to_vec(&unanswered).unwrap()).unwrap();
        assert_eq!(
            compile(&app, &files).await.unwrap_err().1,
            "invalid_decision_reference"
        );
    }
}
