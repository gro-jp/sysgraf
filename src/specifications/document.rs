//! Human-readable specifications with links to captured evidence.
use super::{CapturedSource, Draft, Reference, ReferenceKind, Status, Text};
use sha2::{Digest, Sha256};

fn escape(value: &str) -> String {
    let mut out = String::new();
    for character in value.chars() {
        match character {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '\\' | '`' | '*' | '_' | '{' | '}' | '[' | ']' | '(' | ')' | '#' | '+' | '-' | '!'
            | '|' => {
                out.push('\\');
                out.push(character);
            }
            _ => out.push(character),
        }
    }
    out
}
fn anchor(reference: &Reference) -> String {
    format!(
        "source-{:x}",
        Sha256::digest(serde_json::to_vec(reference).unwrap())
    )
}
fn localized(text: &Text, languages: &[&str]) -> String {
    languages
        .iter()
        .map(|lang| escape(if *lang == "ja" { &text.ja } else { &text.en }))
        .collect::<Vec<_>>()
        .join(" / ")
}
fn label(en: &str, ja: &str, languages: &[&str]) -> String {
    languages
        .iter()
        .map(|lang| if *lang == "ja" { ja } else { en })
        .collect::<Vec<_>>()
        .join(" / ")
}
fn kind(reference: &Reference, languages: &[&str]) -> String {
    let (en, ja) = match reference.kind {
        ReferenceKind::Context => ("Bounded context", "境界づけられたコンテキスト"),
        ReferenceKind::Node => ("Concept", "概念"),
        ReferenceKind::Link => ("Relationship", "関係"),
        ReferenceKind::Scenario => ("Scenario", "シナリオ"),
        ReferenceKind::Behavior => ("Behavior case", "振る舞いケース"),
        ReferenceKind::Decision => ("Decision", "意思決定"),
        ReferenceKind::Module => ("KCL module", "KCLモジュール"),
    };
    label(en, ja, languages)
}
/// Plain text from the provider is escaped; original evidence is indented code.
/// References resolve within this self-contained document, including archived KCL.
pub fn markdown(
    source: &CapturedSource,
    drafts: &[Draft],
    reviewed_at: Option<u64>,
    locale: &str,
) -> Result<String, String> {
    if !["en", "ja", "en-ja", "ja-en"].contains(&locale) {
        return Err("invalid_arguments".into());
    }
    let languages = locale.split('-').collect::<Vec<_>>();
    let label = |en, ja| label(en, ja, &languages);
    let mut out = format!(
        "# {}\n\n",
        label("Project specification", "プロジェクト仕様書")
    );
    out.push_str(&format!(
        "**{}:** {}\n\n",
        label("Review status", "レビュー状況"),
        if reviewed_at.is_some() {
            label("Reviewed", "レビュー済み")
        } else {
            label("Unreviewed draft", "未レビューの草案")
        }
    ));
    for (name, value) in [
        (label("Project", "プロジェクト"), source.project.clone()),
        (
            label("Source revision", "ソースリビジョン"),
            source.revision.clone(),
        ),
        (
            label("Input fingerprint", "入力フィンガープリント"),
            source.input_hash.clone(),
        ),
    ] {
        out.push_str(&format!("**{name}:** {}\n\n", escape(&value)));
    }
    out.push_str(&format!(
        "**{}:** {}\n\n",
        label("Artifact fingerprint", "生成物のフィンガープリント"),
        super::artifact_hash(source, drafts)
    ));
    if let Some(time) = reviewed_at {
        out.push_str(&format!(
            "**{}:** {time}\n\n",
            label("Review time (Unix seconds)", "レビュー時刻（Unix秒）")
        ));
    }
    out.push_str(&format!("{}\n\n",label("Generated specifications require human judgment. Behavior-test descriptions are not executed test results. Raw KCL is archived below; semantic generation does not extract arbitrary KCL checks.","生成された仕様には人による判断が必要です。振る舞いテストの記述はテスト実行結果ではありません。元のKCLは末尾に保存されていますが、意味情報からの生成では任意のKCLチェックを抽出しません。")));
    for draft in drafts {
        out.push_str(&format!(
            "## {}\n\n{}\n\n",
            localized(&draft.title, &languages),
            localized(&draft.summary, &languages)
        ));
        for section in &draft.sections {
            let section_kind = match section.kind {
                super::SectionKind::Requirements => label("Requirements", "要件"),
                super::SectionKind::Architecture => label("Architecture", "アーキテクチャ"),
                super::SectionKind::Data => label("Data", "データ"),
                super::SectionKind::Api => label("API", "API"),
                super::SectionKind::Ui => label("UI", "UI"),
                super::SectionKind::Events => label("Events", "イベント"),
                super::SectionKind::BehaviorTests => label("Behavior tests", "振る舞いテスト"),
                super::SectionKind::OpenQuestions => label("Open questions", "未解決の質問"),
            };
            let status = match section.status {
                Status::SourceBased => label("Source-based", "ソースに基づく"),
                Status::Proposed => label("Proposed addition", "追加の提案"),
            };
            out.push_str(&format!(
                "### {}\n\n**{}:** {status}\n\n",
                localized(&section.title, &languages),
                label("Basis", "根拠")
            ));
            out.push_str(&format!(
                "**{}:** {section_kind}\n\n",
                label("Section type", "セクションの種類")
            ));
            for lang in &languages {
                if languages.len() > 1 {
                    out.push_str(if *lang == "ja" {
                        "**日本語**\n\n"
                    } else {
                        "**English**\n\n"
                    });
                }
                out.push_str(&escape(if *lang == "ja" {
                    &section.content.ja
                } else {
                    &section.content.en
                }));
                out.push_str("\n\n");
            }
            out.push_str(&format!("**{}:**\n\n", label("Sources", "出典")));
            for reference in &section.sources {
                out.push_str(&format!(
                    "- [{}: {}](#{})\n",
                    kind(reference, &languages),
                    escape(&reference.id),
                    anchor(reference)
                ));
            }
            out.push('\n');
        }
    }
    out.push_str(&format!(
        "## {}\n\n",
        label("Captured evidence", "保存された根拠資料")
    ));
    for reference in &source.catalog {
        out.push_str(&format!(
            "<a id=\"{}\"></a>\n\n### {}: {}\n\n",
            anchor(reference),
            kind(reference, &languages),
            escape(&reference.id)
        ));
        let value = match reference.kind {
            ReferenceKind::Module => source
                .files
                .get(&reference.id)
                .cloned()
                .ok_or("spec_source")?,
            _ => {
                let value = match reference.kind {
                    ReferenceKind::Context => &source.model["contexts"][&reference.id],
                    ReferenceKind::Node => &source.model["nodes"][&reference.id],
                    ReferenceKind::Link => &source.model["links"][&reference.id],
                    ReferenceKind::Scenario => &source.model["scenarios"][&reference.id],
                    ReferenceKind::Behavior => &source.model["behaviors"][&reference.id],
                    ReferenceKind::Decision => source
                        .decisions
                        .iter()
                        .find(|value| value["id"] == reference.id)
                        .ok_or("spec_source")?,
                    ReferenceKind::Module => unreachable!(),
                };
                serde_json::to_string_pretty(value).map_err(|_| "spec_source")?
            }
        };
        for line in value.lines() {
            out.push_str("    ");
            out.push_str(line);
            out.push('\n');
        }
        out.push('\n');
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::specifications::{Reference, ReferenceKind, capture, validate};
    use serde_json::json;
    use std::collections::{BTreeMap, BTreeSet};
    #[test]
    fn documents_preserve_language_order_and_resolve_sources_without_executable_markup() {
        let source=capture("demo",BTreeMap::from([("model.k".into(),"model: Project {}\n```\n<script>raw</script>".into())]),json!({"name":{"en":"Project","ja":"計画"},"description":{},"contexts":{},"nodes":{},"links":{},"scenarios":{}}),vec![json!({"id":"ADR-1","selected":{"answer":"Choice"}})]).unwrap();
        let references = BTreeSet::from([Reference {
            kind: ReferenceKind::Decision,
            id: "ADR-1".into(),
        }]);
        let draft=validate(json!({"title":{"en":"English title","ja":"日本語タイトル"},"summary":{"en":"Summary","ja":"概要"},"sections":[{"id":"one","kind":"behavior_tests","status":"proposed","title":{"en":"Test","ja":"テスト"},"content":{"en":"<script>alert(1)</script> ![image](https://invalid.example)\n# injected","ja":"振る舞い"},"sources":references}]}),&references,&references).unwrap();
        for locale in ["en", "ja", "en-ja", "ja-en"] {
            let output = markdown(&source, std::slice::from_ref(&draft), None, locale).unwrap();
            assert!(output.contains(&source.revision));
            assert!(output.contains(&source.input_hash));
            let output_hash = format!(
                "{:x}",
                Sha256::digest(
                    serde_json::to_vec(&(&source.input_hash, std::slice::from_ref(&draft)))
                        .unwrap()
                )
            );
            assert!(output.contains(&output_hash));
            assert!(output.contains(if locale == "ja" {
                "振る舞いテスト"
            } else {
                "Behavior tests"
            }));
            assert!(output.contains("ADR\\-1"));
            assert!(output.contains("    <script>raw</script>"));
            assert!(!output.contains("\n<script>"));
            assert!(!output.contains("![image](https://invalid.example)"));
            if locale.contains('-') {
                assert_eq!(
                    output.find("日本語タイトル").unwrap() < output.find("English title").unwrap(),
                    locale == "ja-en"
                );
            }
            let anchor = anchor(references.iter().next().unwrap());
            assert!(output.contains(&format!("](#{anchor})")));
            assert!(output.contains(&format!("id=\"{anchor}\"")));
        }
        assert!(markdown(&source, &[draft], Some(42), "fr").is_err());
    }
}
