//! Installed generator identities and capabilities. Profiles are trusted application plugins;
//! generated project content cannot register one or change its capabilities.
use crate::specifications::Text;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{collections::BTreeMap, sync::Arc};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ProfileDescriptor {
    pub id: String,
    pub name: Text,
    pub description: Text,
    pub language: String,
    pub toolchain: String,
    pub frameworks: Vec<String>,
}

pub trait GeneratorProfile: Send + Sync {
    fn descriptor(&self) -> ProfileDescriptor;
    fn source_policy(&self) -> SourcePolicy;
    fn scaffold(&self) -> crate::generation::Files;
    fn runtime_contract(&self) -> RuntimeContract;
    fn test_evidence(&self, listing: &str, run: &str) -> Result<TestEvidence, String>;
    fn authoring_contract(&self) -> Value;
    fn readme(&self) -> String;
}

pub struct TestEvidence {
    pub inventory: Vec<String>,
    pub observation: crate::generation::TestObservation,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RuntimeContract {
    pub default_image: String,
    pub compile_failure_code: i32,
    pub test_failure_code: i32,
    pub image_labels: BTreeMap<String, String>,
    pub prepare: Vec<Vec<String>>,
    pub reset: Vec<Vec<String>>,
    pub build: Vec<String>,
    pub inventory: Vec<String>,
    pub acceptance: Vec<String>,
    pub all_tests: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SourcePolicy {
    pub acceptance: String,
    pub required: Vec<String>,
    /// Directory and extension pairs, interpreted only after core path validation.
    pub writable: Vec<(String, String)>,
    pub reserved: Vec<String>,
}

struct Entry {
    descriptor: ProfileDescriptor,
    profile: Arc<dyn GeneratorProfile>,
}

pub struct Registry {
    entries: BTreeMap<String, Entry>,
}

impl Registry {
    pub fn builtin() -> Self {
        Self::new(vec![Arc::new(RustHarm)]).expect("valid built-in generator")
    }

    pub fn new(profiles: Vec<Arc<dyn GeneratorProfile>>) -> Result<Self, &'static str> {
        let mut entries = BTreeMap::new();
        for profile in profiles {
            let descriptor = profile.descriptor();
            if !valid(&descriptor) || entries.contains_key(&descriptor.id) {
                return Err("generation_profile");
            }
            entries.insert(
                descriptor.id.clone(),
                Entry {
                    descriptor,
                    profile,
                },
            );
        }
        Ok(Self { entries })
    }

    pub fn catalog(&self) -> Vec<ProfileDescriptor> {
        self.entries
            .values()
            .map(|entry| entry.descriptor.clone())
            .collect()
    }

    pub fn get(&self, id: &str) -> Option<Arc<dyn GeneratorProfile>> {
        self.entries.get(id).map(|entry| Arc::clone(&entry.profile))
    }
}

fn valid(profile: &ProfileDescriptor) -> bool {
    let text = |value: &str| !value.trim().is_empty() && value.len() <= 2_000;
    profile.id.len() <= 80
        && profile
            .id
            .bytes()
            .next()
            .is_some_and(|c| c.is_ascii_lowercase())
        && profile
            .id
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
        && [
            &profile.name.en,
            &profile.name.ja,
            &profile.description.en,
            &profile.description.ja,
            &profile.language,
            &profile.toolchain,
        ]
        .into_iter()
        .all(|value| text(value))
        && profile.frameworks.len() <= 32
        && profile.frameworks.iter().all(|value| text(value))
}

pub(crate) struct RustHarm;
impl GeneratorProfile for RustHarm {
    fn authoring_contract(&self) -> Value {
        json!({
            "instructions":"Use Axum 0.8.9, Maud 0.27.0, Tokio 1.54.1, Serde 1.0.230, serde_json 1.0.157, Tower 0.5.3. Implement pub fn router() -> axum::Router in src/lib.rs. Import the application crate as sysgraf_generated. Main and HTMX are supplied unchanged.",
            "crate_name":"sysgraf_generated",
            "manifest":include_str!("../generators/rust-harm/Cargo.toml"),
            "main":include_str!("../generators/rust-harm/src/main.rs"),
            "acceptance_file":crate::generation::ACCEPTANCE,
            "allowed_source_patterns":["src/**/*.rs","static/**/*.js","static/**/*.css"],
            "reserved_paths":["Cargo.toml","Cargo.lock","src/main.rs","static/htmx.min.js","rust-toolchain.toml","HTMX-LICENSE.txt"]
        })
    }
    fn readme(&self) -> String {
        "# Generated Rust/HARM project / 生成された Rust/HARM プロジェクト\n\nInstall Rust 1.100.1 using rustup, then run:\n\nrustup で Rust 1.100.1 をインストールして、次のコマンドを実行してください。\n\n```sh\ncargo test --locked\ncargo run --locked --bin app\n```\n\nOpen http://127.0.0.1:3001 (or set PORT). The first build may download locked dependencies.\n\nhttp://127.0.0.1:3001 を開いてください（PORT で変更できます）。初回ビルドでは固定された依存パッケージのダウンロードが必要な場合があります。\n\nHTMX retains HTMX-LICENSE.txt; Cargo.lock records dependency versions with their own licenses.\nHTMX は HTMX-LICENSE.txt、依存パッケージはそれぞれのライセンスに従います。\n".into()
    }
    fn test_evidence(&self, listing: &str, run: &str) -> Result<TestEvidence, String> {
        rust_test_evidence(listing, run)
    }
    fn runtime_contract(&self) -> RuntimeContract {
        let command = |parts: &[&str]| parts.iter().map(|part| (*part).to_owned()).collect();
        RuntimeContract {
            default_image: crate::generation_runtime::DEFAULT_IMAGE.into(),
            compile_failure_code: 101,
            test_failure_code: 101,
            image_labels: [("io.sysgraf.rust".into(), "1.100.1".into())].into(),
            prepare: vec![
                command(&[
                    "cp",
                    "-R",
                    "--preserve=timestamps",
                    "/opt/cargo",
                    "/work/cargo",
                ]),
                command(&[
                    "cp",
                    "-R",
                    "--preserve=timestamps",
                    "/opt/target",
                    "/work/target",
                ]),
            ],
            reset: vec![command(&[
                "cargo",
                "clean",
                "--package",
                "sysgraf_generated",
                "--offline",
            ])],
            build: command(&[
                "cargo",
                "test",
                "--locked",
                "--offline",
                "--all-targets",
                "--no-run",
            ]),
            inventory: command(&[
                "cargo",
                "test",
                "--locked",
                "--offline",
                "--test",
                "acceptance",
                "--",
                "--list",
                "--color",
                "never",
            ]),
            acceptance: command(&[
                "cargo",
                "test",
                "--locked",
                "--offline",
                "--test",
                "acceptance",
                "--",
                "--test-threads=1",
                "--color",
                "never",
            ]),
            all_tests: command(&[
                "cargo",
                "test",
                "--locked",
                "--offline",
                "--all-targets",
                "--",
                "--test-threads=1",
                "--color",
                "never",
            ]),
        }
    }
    fn scaffold(&self) -> crate::generation::Files {
        [
            (
                "Cargo.toml",
                include_str!("../generators/rust-harm/Cargo.toml"),
            ),
            (
                "Cargo.lock",
                include_str!("../generators/rust-harm/Cargo.lock"),
            ),
            (
                "src/main.rs",
                include_str!("../generators/rust-harm/src/main.rs"),
            ),
            (
                "static/htmx.min.js",
                include_str!("../static/vendor/htmx.min.js"),
            ),
            (
                "HTMX-LICENSE.txt",
                include_str!("../static/vendor/HTMX-LICENSE"),
            ),
            (
                "rust-toolchain.toml",
                "[toolchain]\nchannel = \"1.100.1\"\nprofile = \"minimal\"\n",
            ),
        ]
        .into_iter()
        .map(|(name, content)| (name.into(), content.into()))
        .collect()
    }
    fn source_policy(&self) -> SourcePolicy {
        SourcePolicy {
            acceptance: "tests/acceptance.rs".into(),
            required: vec!["src/lib.rs".into()],
            writable: vec![
                ("src".into(), ".rs".into()),
                ("static".into(), ".js".into()),
                ("static".into(), ".css".into()),
            ],
            reserved: vec!["src/main.rs".into(), "static/htmx.min.js".into()],
        }
    }
    fn descriptor(&self) -> ProfileDescriptor {
        ProfileDescriptor {
            id: "rust-harm-v1".into(),
            name: Text { en: "Rust / HARM".into(), ja: "Rust / HARM".into() },
            description: Text {
                en: "Rust with Axum, Maud and HTMX; fixed dependencies and isolated test-first execution.".into(),
                ja: "Rust・Axum・Maud・HTMX。固定した依存関係を使用し、隔離環境でテストを先に実行します。".into(),
            },
            language: "Rust".into(),
            toolchain: "1.100.1".into(),
            frameworks: ["Axum", "Maud", "HTMX"].map(String::from).into(),
        }
    }
}

// Rust's harness emits failure details after the status section; those details are
// application output and must never create or replace test observations.
fn rust_test_evidence(listing: &str, run: &str) -> Result<TestEvidence, String> {
    let inventory = listing
        .lines()
        .filter_map(|line| line.strip_suffix(": test"))
        .map(String::from)
        .collect();
    let mut statuses = BTreeMap::new();
    for line in run.split("\nfailures:").next().unwrap_or_default().lines() {
        let Some(rest) = line.strip_prefix("test ") else {
            continue;
        };
        let Some((name, status)) = rest.split_once(" ... ") else {
            continue;
        };
        if !["ok", "FAILED"].contains(&status)
            || statuses
                .insert(name.to_owned(), status.to_owned())
                .is_some()
        {
            return Err("generation_results".into());
        }
    }
    let passed: Vec<_> = statuses
        .iter()
        .filter(|(_, status)| status.as_str() == "ok")
        .map(|(name, _)| name.clone())
        .collect();
    let failed: Vec<_> = statuses
        .iter()
        .filter(|(_, status)| status.as_str() == "FAILED")
        .map(|(name, _)| name.clone())
        .collect();
    let summary = format!(
        "test result: {}. {} passed; {} failed; 0 ignored; 0 measured; 0 filtered out;",
        if failed.is_empty() { "ok" } else { "FAILED" },
        passed.len(),
        failed.len()
    );
    if !run.lines().any(|line| line.starts_with(&summary)) {
        return Err("generation_results".into());
    }
    Ok(TestEvidence {
        inventory,
        observation: crate::generation::TestObservation { passed, failed },
    })
}
