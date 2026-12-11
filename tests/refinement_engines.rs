use sysgraf::{
    providers::Engine,
    refinement_history::{Conversation, Status, Store},
    scope::Request,
};

#[test]
fn transcript_keeps_each_engine_immutable_and_reads_legacy_turns() {
    let root = tempfile::tempdir().unwrap();
    let id = "00000000-0000-4000-8000-000000000001";
    let job = "00000000-0000-4000-8000-000000000002";
    let store = Store::new(root.path(), "demo").unwrap();
    let mut record = Conversation::new("demo", id).unwrap();
    record
        .append(
            job,
            &"a".repeat(64),
            "Review this flow",
            "en",
            Request {
                kind: "project".into(),
                id: String::new(),
            },
        )
        .unwrap();
    record.turns[0].engine = Some(Engine::Agy);
    store.save(&record).unwrap();
    record
        .finish(job, Status::Answered, "Reviewed without changes")
        .unwrap();
    store.save(&record).unwrap();
    assert_eq!(store.read(id).unwrap().turns[0].engine, Some(Engine::Agy));
    record.turns[0].engine = Some(Engine::Claude);
    assert!(store.save(&record).is_err());
    let mut legacy = serde_json::to_value(store.read(id).unwrap()).unwrap();
    legacy["turns"][0].as_object_mut().unwrap().remove("engine");
    let legacy: Conversation = serde_json::from_value(legacy).unwrap();
    assert_eq!(legacy.turns[0].engine, None);
    legacy.validate().unwrap();
}
