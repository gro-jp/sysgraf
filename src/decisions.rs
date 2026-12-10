use crate::*;

fn records(session: &interviews::Interview) -> Vec<Value> {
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
                "ユーザー自身の理由は別途記録されていません。結果・影響と振る舞い仕様は未策定です。",
            ]
        } else {
            [
                "Story",
                "Decision",
                "Alternatives and tradeoffs",
                "Recommended",
                "Selected",
                "Source",
                "No separate user rationale was recorded. Consequences and behavior specifications still need formulation.",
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
    }
}
