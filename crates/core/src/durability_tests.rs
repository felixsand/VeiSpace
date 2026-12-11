use super::*;
use std::path::Path;
use std::process::Command;

const INTERRUPTED: i32 = 73;

pub(super) fn interrupt_at(point: &str) {
    if std::env::var("VEISPACE_C59_INTERRUPT").as_deref() == Ok(point) {
        std::process::exit(INTERRUPTED);
    }
}

fn config(path: &Path, program: &str) -> VeilidConfig {
    let mut config = VeilidConfig::new(program, "VeiSpace", "org", path.to_str(), None);
    config.protected_store.always_use_insecure_storage = true;
    config
}

async fn pair(engine: &Engine) -> (Vec<u8>, Vec<u8>) {
    (
        engine.table.load(SNAPSHOT, NOTE).await.unwrap().unwrap(),
        engine.table.load(PENDING, NOTE).await.unwrap().unwrap(),
    )
}

#[tokio::test]
async fn interrupted_edits_restore_matching_pairs() {
    if let Some(path) = std::env::var_os("VEISPACE_C59_DIRECTORY") {
        let mut engine = Engine::open(config(Path::new(&path), "VeiSpaceCrash"))
            .await
            .unwrap();
        engine.edit("replacement").await.unwrap();
        panic!("edit returned without reaching the requested interruption");
    }

    for point in ["before_commit", "after_commit"] {
        let root = tempfile::tempdir().unwrap();
        let config = config(root.path(), "VeiSpaceCrash");
        let mut engine = Engine::open(config.clone()).await.unwrap();
        engine.create().await.unwrap();
        engine.edit("original").await.unwrap();
        let original = pair(&engine).await;
        engine.shutdown().await;

        let status = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "durability_tests::interrupted_edits_restore_matching_pairs",
            ])
            .env("VEISPACE_C59_DIRECTORY", root.path())
            .env("VEISPACE_C59_INTERRUPT", point)
            .status()
            .unwrap();
        assert_eq!(status.code(), Some(INTERRUPTED));
        let engine = Engine::open(config).await.unwrap();
        let recovered = pair(&engine).await;
        if point == "before_commit" {
            assert_eq!(recovered, original);
        } else {
            assert_eq!(engine.read().await.unwrap().as_deref(), Some("replacement"));
            assert_eq!(engine.pending_revision_count().await.unwrap(), 3);
            assert_ne!(recovered.1, original.1);
        }
        engine.shutdown().await;
    }
}

#[tokio::test]
async fn rejected_backend_write_preserves_pair_and_allows_retry() {
    let root = tempfile::tempdir().unwrap();
    let config = config(root.path(), "VeiSpaceRejected");
    let mut engine = Engine::open(config.clone()).await.unwrap();
    engine.create().await.unwrap();
    engine.edit("saved").await.unwrap();
    let original = pair(&engine).await;

    // Reject the pending mutation after SQLite has staged the snapshot mutation.
    let path = Path::new(&config.table_store.directory).join(engine.table.table_name());
    let db =
        rusqlite::Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE)
            .unwrap();
    db.execute_batch("CREATE TRIGGER reject_pending BEFORE INSERT ON column_1 BEGIN SELECT RAISE(ABORT, 'fixture failure'); END;").unwrap();
    assert!(matches!(
        engine.edit("candidate").await,
        Err(Error::Storage)
    ));
    assert_eq!(pair(&engine).await, original);
    db.execute_batch("DROP TRIGGER reject_pending").unwrap();
    drop(db);
    engine.shutdown().await;

    let mut engine = Engine::open(config.clone()).await.unwrap();
    assert_eq!(pair(&engine).await, original);
    engine.edit("candidate").await.unwrap();
    let retried = pair(&engine).await;
    assert_ne!(retried.1, original.1);
    engine.shutdown().await;
    let engine = Engine::open(config).await.unwrap();
    assert_eq!(pair(&engine).await, retried);
    engine.shutdown().await;
}

#[tokio::test]
async fn history_growth_can_exhaust_snapshot_budget() {
    let root = tempfile::tempdir().unwrap();
    let config = config(root.path(), "VeiSpaceBudget");
    let mut engine = Engine::open(config.clone()).await.unwrap();
    assert!(engine.document_usage().await.unwrap().is_none());
    engine.create().await.unwrap();
    engine.edit("Göteborg").await.unwrap();
    let baseline = engine.document_usage().await.unwrap().unwrap();
    assert_eq!(baseline.logical_utf8_bytes, "Göteborg".len());

    // Deterministic varied text keeps deleted content from compressing away.
    let mut seed = 41_u32;
    for _ in 0..24 {
        let new_text: String = (0..256 * 1024)
            .map(|_| {
                seed ^= seed << 13;
                seed ^= seed >> 17;
                seed ^= seed << 5;
                char::from(b' ' + (seed % 95) as u8)
            })
            .collect();

        let previous = pair(&engine).await;
        match engine.edit(&new_text).await {
            Ok(()) => engine.edit("Göteborg").await.unwrap(),
            Err(Error::Limit) => {
                let usage = engine.document_usage().await.unwrap().unwrap();
                assert_eq!(usage.logical_utf8_bytes, baseline.logical_utf8_bytes);
                assert!(usage.retained_operations > baseline.retained_operations);
                assert!(usage.snapshot_bytes > baseline.snapshot_bytes);
                assert_ne!(usage.frontier, baseline.frontier);
                assert_eq!(usage.snapshot_bytes, previous.0.len());
                assert_eq!(pair(&engine).await, previous);
                engine.shutdown().await;
                let engine = Engine::open(config).await.unwrap();
                assert_eq!(pair(&engine).await, previous);
                assert_eq!(engine.read().await.unwrap().as_deref(), Some("Göteborg"));
                engine.shutdown().await;
                return;
            }
            Err(error) => panic!("unexpected failure: {error}"),
        }
    }
    panic!("fixture did not exhaust the snapshot budget");
}

#[tokio::test]
async fn legacy_pending_token_preserves_existing_note_as_first_revision() {
    let root = tempfile::tempdir().unwrap();
    let config = config(root.path(), "VeiSpaceLegacyPending");
    let mut engine = Engine::open(config.clone()).await.unwrap();
    engine.create().await.unwrap();
    engine.edit("legacy baseline").await.unwrap();
    engine.table.store(PENDING, NOTE, &[29; 16]).await.unwrap();
    engine.shutdown().await;

    let mut engine = Engine::open(config.clone()).await.unwrap();
    assert_eq!(engine.pending_revision_count().await.unwrap(), 1);
    engine.edit("offline replacement").await.unwrap();
    engine.shutdown().await;

    let engine = Engine::open(config).await.unwrap();
    assert_eq!(engine.pending_revision_count().await.unwrap(), 2);
    assert_eq!(
        engine.recover_pending_revision(0).await.unwrap().as_deref(),
        Some("legacy baseline")
    );
    assert_eq!(
        engine.recover_pending_revision(1).await.unwrap().as_deref(),
        Some("offline replacement")
    );
    engine.shutdown().await;
}

#[tokio::test]
async fn local_publication_status_preserves_recovery_and_surfaces_invalid_metadata() {
    let root = tempfile::tempdir().unwrap();
    let config = config(root.path(), "VeiSpacePublicationStatus");
    let mut engine = Engine::open(config.clone()).await.unwrap();
    assert_eq!(
        engine.pending_publication().await.unwrap(),
        PendingPublication::Empty
    );
    engine.create().await.unwrap();
    engine.edit("offline first").await.unwrap();
    engine.edit("offline second").await.unwrap();
    let saved = pair(&engine).await;
    engine.shutdown().await;

    let engine = Engine::open(config).await.unwrap();
    assert_eq!(
        engine.pending_publication().await.unwrap(),
        PendingPublication::LocalOnly {
            recoverable_revisions: 3
        }
    );
    assert_eq!(
        engine.recover_pending_revision(1).await.unwrap().as_deref(),
        Some("offline first")
    );
    assert_eq!(
        engine.recover_pending_revision(2).await.unwrap().as_deref(),
        Some("offline second")
    );
    assert_eq!(pair(&engine).await, saved);

    engine.table.store(PENDING, NOTE, b"invalid").await.unwrap();
    assert!(matches!(
        engine.pending_publication().await,
        Err(Error::InvalidPending)
    ));
    assert_eq!(
        engine.read().await.unwrap().as_deref(),
        Some("offline second")
    );
    engine.shutdown().await;
}
