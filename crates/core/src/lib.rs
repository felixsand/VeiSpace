mod document;
mod pending;
mod writer;

use document::Document;
use pending::PendingRevisions;
use std::sync::Arc;
use thiserror::Error;
use veilid_core::{api_startup, TableDB, VeilidAPI, VeilidConfig, CRYPTO_KIND_VLD0};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
const NOTE: &[u8] = b"example-note";
const SNAPSHOT: u32 = 0;
const PENDING: u32 = 1;

#[derive(Debug, Error)]
pub enum Error {
    #[error("Pending revision record is invalid")]
    InvalidPending,
    #[error("Local replica already has a writer")]
    Busy,
    #[error("Veilid startup failed")]
    Startup,
    #[error("Veilid cryptographic service unavailable")]
    Crypto,
    #[error("Storage unavailable or transaction failed")]
    Storage,
    #[error("Document already exists")]
    Exists,
    #[error("Create the document first")]
    Missing,
    #[error("Stored document could not be restored")]
    InvalidSnapshot,
    #[error("Local example document limit exceeded")]
    Limit,
    #[error("Document edit failed")]
    Edit,
    #[error("Network lifecycle transition failed")]
    Lifecycle,
}

// Keep dependency error payloads out of diagnostics: they may contain paths or secrets.
fn backend_error<E>(operation: &'static str, error: E, mapped: Error) -> Error {
    #[cfg(all(test, not(target_arch = "wasm32")))]
    eprintln!(
        "VeiSpace backend failure: {operation}; variant={:?}",
        std::mem::discriminant(&error)
    );
    let _ = (operation, error);
    mapped
}

/// Measurements for one committed full Loro snapshot.
#[derive(Debug, PartialEq, Eq)]
pub struct DocumentUsage {
    pub logical_utf8_bytes: usize,
    pub snapshot_bytes: usize,
    pub retained_operations: usize,
    pub frontier: loro::Frontiers,
}

/// Publication eligibility for the local notes profile.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PendingPublication {
    /// There is no document with pending revisions.
    Empty,
    /// Revisions are recoverable locally and have no authenticated Space binding.
    LocalOnly { recoverable_revisions: usize },
}

/// Single-writer local example profile. Never attach implicitly.
pub struct Engine {
    api: VeilidAPI,
    table: TableDB,
    writer: writer::Writer,
}

impl Engine {
    pub async fn start(directory: Option<&str>) -> Result<Self, Error> {
        let mut config = VeilidConfig::new("VeiSpaceNotes", "VeiSpace", "org", directory, None);
        config.namespace = "veispace_notes_v1".to_owned();
        config.protected_store.allow_insecure_fallback = false;
        Self::open(config).await
    }

    async fn open(config: VeilidConfig) -> Result<Self, Error> {
        let writer = writer::Writer::acquire(&config).await?;
        let api = api_startup(Arc::new(|_| {}), config)
            .await
            .map_err(|error| backend_error("api_startup", error, Error::Startup))?;
        let result = async {
            drop(
                api.protected_store()
                    .map_err(|error| backend_error("protected_store", error, Error::Storage))?,
            );
            let table = api
                .table_store()
                .map_err(|error| backend_error("table_store", error, Error::Storage))?
                .open("local_notes_v1", 2)
                .await
                .map_err(|error| backend_error("table_open", error, Error::Storage))?;
            Ok(table)
        }
        .await;
        match result {
            Ok(table) => Ok(Self { api, table, writer }),
            Err(error) => {
                api.shutdown().await;
                Err(error)
            }
        }
    }

    pub async fn attach(&self) -> Result<(), Error> {
        self.api.attach().await.map_err(|_| Error::Lifecycle)
    }

    pub async fn detach(&self) -> Result<(), Error> {
        self.api.detach().await.map_err(|_| Error::Lifecycle)
    }

    pub async fn shutdown(self) {
        drop(self.table);
        self.api.shutdown().await;
        self.writer.release().await;
    }

    async fn load_snapshot(&self) -> Result<Option<Vec<u8>>, Error> {
        self.table
            .load(SNAPSHOT, NOTE)
            .await
            .map_err(|_| Error::Storage)
    }

    async fn load(&self) -> Result<Option<Document>, Error> {
        self.load_snapshot()
            .await?
            .as_deref()
            .map(Document::restore)
            .transpose()
    }

    /// Measure the stored full snapshot, or return `None` if no note exists.
    pub async fn document_usage(&self) -> Result<Option<DocumentUsage>, Error> {
        self.load_snapshot()
            .await?
            .map(|snapshot| Document::restore(&snapshot).map(|doc| doc.usage(snapshot.len())))
            .transpose()
    }

    pub async fn read(&self) -> Result<Option<String>, Error> {
        Ok(self.load().await?.map(|doc| doc.contents()))
    }

    pub async fn create(&mut self) -> Result<(), Error> {
        if self.load().await?.is_some() {
            return Err(Error::Exists);
        }
        self.persist(&Document::new(), PendingRevisions::default())
            .await
    }

    pub async fn edit(&mut self, value: &str) -> Result<(), Error> {
        let doc = self.load().await?.ok_or(Error::Missing)?;
        let pending = self.pending(&doc).await?;
        doc.replace(value)?;
        self.persist(&doc, pending).await
    }

    async fn pending(&self, doc: &Document) -> Result<PendingRevisions, Error> {
        let bytes = self
            .table
            .load(PENDING, NOTE)
            .await
            .map_err(|_| Error::Storage)?
            .ok_or(Error::InvalidPending)?;
        PendingRevisions::decode(&bytes, doc.frontier())
    }

    /// Count locally recoverable pending revisions, oldest first.
    pub async fn pending_revision_count(&self) -> Result<usize, Error> {
        match self.load().await? {
            Some(doc) => Ok(self.pending(&doc).await?.len()),
            None => Ok(0),
        }
    }

    /// Report why this engine's local pending edits cannot enter publication.
    ///
    /// Storage and pending-index failures are returned as errors. A local
    /// frontier or change token does not establish a Space, author, or grant.
    pub async fn pending_publication(&self) -> Result<PendingPublication, Error> {
        match self.pending_revision_count().await? {
            0 => Ok(PendingPublication::Empty),
            recoverable_revisions => Ok(PendingPublication::LocalOnly {
                recoverable_revisions,
            }),
        }
    }

    /// Recover a local revision from its zero-based index.
    pub async fn recover_pending_revision(&self, index: usize) -> Result<Option<String>, Error> {
        let Some(doc) = self.load().await? else {
            return Ok(None);
        };
        let pending = self.pending(&doc).await?;
        pending
            .get(index)
            .map(|frontier| doc.contents_at(frontier))
            .transpose()
    }

    async fn persist(&self, doc: &Document, pending: PendingRevisions) -> Result<(), Error> {
        let bytes = doc.snapshot()?;
        // A fresh local change token identifies the latest unsent snapshot.
        let token = self
            .api
            .crypto()
            .map_err(|_| Error::Crypto)?
            .get(CRYPTO_KIND_VLD0)
            .ok_or(Error::Crypto)?
            .random_bytes(16);
        let pending = pending.encode(&token, doc.frontier())?;
        let tx = self.table.transact();
        if tx.store(SNAPSHOT, NOTE, &bytes).await.is_err()
            || tx.store(PENDING, NOTE, &pending).await.is_err()
        {
            tx.rollback();
            return Err(Error::Storage);
        }
        #[cfg(all(test, not(target_arch = "wasm32")))]
        durability_tests::interrupt_at("before_commit");
        tx.commit().await.map_err(|_| Error::Storage)?;
        #[cfg(all(test, not(target_arch = "wasm32")))]
        durability_tests::interrupt_at("after_commit");
        Ok(())
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    // Exercise the same socket helper as RawTcpProtocolHandler before
    // starting two nodes. Preserve only the failure category and OS code.
    async fn reachable(address: std::net::SocketAddr) -> bool {
        use veilid_core::tools::{connect_async_tcp_stream, TimeoutOr};
        match connect_async_tcp_stream(None, address, 3000).await {
            Ok(TimeoutOr::Value(_)) => true,
            Ok(TimeoutOr::Timeout) => {
                eprintln!("TCP connect timed out");
                false
            }
            Err(error) => {
                eprintln!(
                    "TCP connect failed {:?} OS code {:?}",
                    error.kind(),
                    error.raw_os_error()
                );
                false
            }
        }
    }

    async fn bootstrap_preflight(endpoints: [&str; 2]) -> bool {
        for endpoint in endpoints {
            let Some(host) = endpoint.strip_prefix("tcp://") else {
                continue;
            };
            match tokio::net::lookup_host(host).await {
                Ok(addresses) => {
                    for address in addresses.take(4) {
                        if reachable(address).await {
                            eprintln!("Bootstrap TCP connection succeeded. Starting Veilid peers.");
                            return true;
                        }
                    }
                }
                Err(error) => eprintln!("Bootstrap lookup failed {:?}", error.kind()),
            }
        }
        false
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn tcp_preflight_stream_roundtrip() {
        use veilid_core::tools::{connect_async_tcp_stream, TimeoutOr};
        tokio::time::timeout(std::time::Duration::from_secs(5), async {
            let server = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            let address = server.local_addr().unwrap();
            let TimeoutOr::Value(client) =
                connect_async_tcp_stream(None, address, 2000).await.unwrap()
            else {
                panic!("Loopback connect timed out")
            };
            let (peer, _) = server.accept().await.unwrap();
            for (sender, receiver, byte) in [(&client, &peer, 5u8), (&peer, &client, 7u8)] {
                loop {
                    sender.writable().await.unwrap();
                    match sender.try_write(&[byte]) {
                        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => continue,
                        result => {
                            assert_eq!(result.unwrap(), 1);
                            break;
                        }
                    }
                }
                let mut buf = [0];
                loop {
                    receiver.readable().await.unwrap();
                    match receiver.try_read(&mut buf) {
                        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => continue,
                        result => {
                            assert_eq!(result.unwrap(), 1);
                            break;
                        }
                    }
                }
                assert_eq!(buf, [byte]);
            }
        })
        .await
        .expect("Loopback exchange timed out");
    }

    #[tokio::test]
    async fn tcp_preflight_distinguishes_closed_and_open_ports() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let endpoint = format!("tcp://{}", listener.local_addr().unwrap());
        assert!(bootstrap_preflight(["", &endpoint]).await);
        drop(listener);
        assert!(!bootstrap_preflight([&endpoint, &endpoint]).await);
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    #[ignore = "requires two peers with access to Veilid bootstrap and DHT routing"]
    async fn veilid_live_delivery() {
        use std::time::Duration;
        use veilid_core::{DHTReportScope, DHTSchema};

        if std::env::var_os("VEISPACE_BOOTSTRAP_DEBUG").is_some() {
            use veilid_core::tracing_subscriber::{
                fmt, layer::SubscriberExt, util::SubscriberInitExt, Layer,
            };
            let logs = fmt::layer().with_ansi(false).with_filter(
                veilid_core::tracing_subscriber::filter::filter_fn(|metadata| {
                    metadata
                        .module_path()
                        .is_some_and(|path| path.contains("bootstrap"))
                }),
            );
            veilid_core::tracing_subscriber::registry()
                .with(logs)
                .try_init()
                .expect("install bootstrap diagnostic logger");
        }

        let direct_bootstrap = std::env::var("VEISPACE_DIRECT_BOOTSTRAP").ok();
        let endpoints = match direct_bootstrap.as_deref() {
            None => None,
            Some("tcp") => Some([
                "tcp://bootstrap-1.veilid.net:5150",
                "tcp://bootstrap-2.veilid.net:5150",
            ]),
            Some("1" | "ws") => Some([
                "ws://bootstrap-1.veilid.net:5150/ws",
                "ws://bootstrap-2.veilid.net:5150/ws",
            ]),
            Some(_) => panic!("VEISPACE_DIRECT_BOOTSTRAP must be tcp or ws"),
        };
        if let Some(tcp) = endpoints.filter(|_| direct_bootstrap.as_deref() == Some("tcp")) {
            assert!(
                tokio::time::timeout(Duration::from_secs(10), bootstrap_preflight(tcp))
                    .await
                    .expect("Bootstrap resolution or connect timed out"),
                "No bootstrap TCP connection established. Skipping two-node startup."
            );
        }
        let root = tempfile::tempdir().unwrap();
        let config = |namespace: &str| {
            let path = root.path().join(namespace);
            let mut config =
                VeilidConfig::new("VeiSpaceLiveProbe", "VeiSpace", "org", path.to_str(), None);
            config.namespace = namespace.into();
            if let Some(endpoints) = endpoints {
                // Both transports retain the default signing keys.
                config.network.routing_table.bootstrap =
                    endpoints.into_iter().map(str::to_owned).collect();
            }
            config.protected_store.always_use_insecure_storage = true;
            config
        };
        let publisher = Engine::open(config("live_publisher")).await.unwrap();
        let receiver = Engine::open(config("live_receiver")).await.unwrap();
        let bootstrap = tokio::time::timeout(Duration::from_secs(120), async {
            publisher.attach().await.unwrap();
            receiver.attach().await.unwrap();
            let mut last_status = None;
            let mut next_report = tokio::time::Instant::now();
            loop {
                let publisher_state = publisher.api.get_state().await.unwrap();
                let receiver_state = receiver.api.get_state().await.unwrap();
                if publisher_state.attachment.public_internet_ready
                    && receiver_state.attachment.public_internet_ready
                {
                    break;
                }
                let status = format!(
                    "publisher: started={} state={:?} live={} reliable={} public={} | receiver: started={} state={:?} live={} reliable={} public={}",
                    publisher_state.network.started,
                    publisher_state.attachment.state,
                    publisher_state.attachment.live_peer_count,
                    publisher_state.attachment.reliable_peer_count,
                    publisher_state.attachment.public_internet_ready,
                    receiver_state.network.started,
                    receiver_state.attachment.state,
                    receiver_state.attachment.live_peer_count,
                    receiver_state.attachment.reliable_peer_count,
                    receiver_state.attachment.public_internet_ready,
                );
                let now = tokio::time::Instant::now();
                if last_status.as_ref() != Some(&status) || now >= next_report {
                    eprintln!("{status}");
                    last_status = Some(status);
                    next_report = now + Duration::from_secs(15);
                }
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
        }).await;
        if bootstrap.is_err() {
            receiver.shutdown().await;
            publisher.shutdown().await;
            panic!("Both peers did not reach public routing readiness within 120 seconds");
        }
        let result = tokio::time::timeout(Duration::from_secs(30), async {
            eprintln!("Both test replicas reached public routing readiness");
            let writer = publisher.api.routing_context().unwrap();
            let reader = receiver.api.routing_context().unwrap();
            let record = writer
                .create_dht_record(CRYPTO_KIND_VLD0, DHTSchema::dflt(1).unwrap(), None)
                .await
                .unwrap();
            let key = record.key();
            let payload = publisher
                .api
                .crypto()
                .unwrap()
                .get(CRYPTO_KIND_VLD0)
                .unwrap()
                .random_bytes(32);
            assert!(writer
                .set_dht_value(key.clone(), 0, payload.clone(), None)
                .await
                .unwrap()
                .is_none());
            let report = writer
                .inspect_dht_record(key.clone(), None, DHTReportScope::Local)
                .await
                .unwrap();
            assert!(!report.offline_subkeys().data().contains(0));
            let opened = reader.open_dht_record(key.clone(), None).await.unwrap();
            assert_eq!(opened.key(), key);
            let value = reader
                .get_dht_value(key.clone(), 0, true)
                .await
                .unwrap()
                .unwrap();
            assert_eq!(value.data(), payload);
            reader.close_dht_record(key.clone()).await.unwrap();
            writer.close_dht_record(key).await.unwrap();
        })
        .await;
        receiver.shutdown().await;
        publisher.shutdown().await;
        result.expect("DHT delivery did not complete within 30 seconds after routing readiness");
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn veilid_local_capabilities() {
        use veilid_core::{DHTSchema, ValueData};

        let root = tempfile::tempdir().unwrap();
        let mut config = VeilidConfig::new(
            "VeiSpaceCaps",
            "VeiSpace",
            "org",
            root.path().to_str(),
            None,
        );
        config.protected_store.always_use_insecure_storage = true;
        config.network.routing_table.bootstrap.clear();
        config.network.upnp = false;
        config.network.protocol.udp.enabled = false;
        config.network.protocol.tcp.connect = false;
        config.network.protocol.tcp.listen = false;
        config.network.protocol.ws.connect = false;
        config.network.protocol.ws.listen = false;
        let engine = Engine::open(config).await.unwrap();
        {
            let store = engine.api.protected_store().unwrap();
            store.save_user_secret("probe", b"fixture").unwrap();
            assert_eq!(
                store.load_user_secret("probe").unwrap().as_deref(),
                Some(b"fixture".as_slice())
            );
            assert!(store.remove_user_secret("probe").unwrap());
        }
        let owner = engine
            .api
            .crypto()
            .unwrap()
            .get(CRYPTO_KIND_VLD0)
            .unwrap()
            .generate_keypair()
            .key();
        assert!(ValueData::new(vec![0; 32768], owner.clone()).is_ok());
        assert!(ValueData::new(vec![0; 32769], owner.clone()).is_err());
        assert!(DHTSchema::dflt(1025).is_err());
        let schema = DHTSchema::dflt(1024).unwrap();
        let key = engine
            .api
            .get_dht_record_key(schema.clone(), owner.clone(), None)
            .await
            .unwrap();
        assert_eq!(
            key,
            engine
                .api
                .get_dht_record_key(schema, owner, None)
                .await
                .unwrap()
        );
        // A local DHT write is not evidence that a different replica received it.
        let routing = engine.api.routing_context().unwrap();
        let record = routing
            .create_dht_record(CRYPTO_KIND_VLD0, DHTSchema::dflt(1).unwrap(), None)
            .await
            .unwrap();
        let record_key = record.key();
        let payload = vec![0x42; 256];
        assert!(routing
            .set_dht_value(record_key.clone(), 0, payload.clone(), None)
            .await
            .unwrap()
            .is_none());
        let local = routing
            .get_dht_value(record_key.clone(), 0, false)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(local.data(), payload);
        let report = routing
            .inspect_dht_record(record_key.clone(), None, veilid_core::DHTReportScope::Local)
            .await
            .unwrap();
        assert!(report.offline_subkeys().data().contains(0));
        routing.close_dht_record(record_key).await.unwrap();
        drop(routing);
        engine.attach().await.unwrap();
        engine.detach().await.unwrap();
        engine.shutdown().await;
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn reopen_keeps_latest_snapshot_and_pending_token() {
        let root = tempfile::tempdir().unwrap();
        let child_path = std::env::var("VEISPACE_TEST_COMMIT_PATH").ok();
        let path = child_path.as_deref().or_else(|| root.path().to_str());
        let mut config = VeilidConfig::new("VeiSpaceTest", "VeiSpace", "org", path, None);
        // Ephemeral test fixture with no OS keyring or network attachment.
        config.protected_store.always_use_insecure_storage = true;
        if std::env::var_os("VEISPACE_CONTENDER").is_some() {
            assert!(matches!(Engine::open(config).await, Err(Error::Busy)));
            return;
        }
        if child_path.is_none() {
            let child = std::process::Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "tests::reopen_keeps_latest_snapshot_and_pending_token",
                ])
                .env("VEISPACE_TEST_COMMIT_PATH", root.path())
                .status()
                .unwrap();
            assert!(child.success());
            let engine = Engine::open(config).await.unwrap();
            assert_eq!(
                engine.read().await.unwrap().as_deref(),
                Some("committed 🌲")
            );
            assert_eq!(engine.pending_revision_count().await.unwrap(), 3);
            assert_eq!(
                engine.recover_pending_revision(0).await.unwrap().as_deref(),
                Some("")
            );
            assert_eq!(
                engine.recover_pending_revision(1).await.unwrap().as_deref(),
                Some("offline first")
            );
            assert_eq!(
                engine.recover_pending_revision(2).await.unwrap().as_deref(),
                Some("committed 🌲")
            );
            assert_eq!(engine.recover_pending_revision(3).await.unwrap(), None);
            engine.shutdown().await;
            return;
        }
        let mut engine = Engine::open(config.clone()).await.unwrap();
        assert!(matches!(Engine::open(config).await, Err(Error::Busy)));
        {
            let crypto = engine.api.crypto().unwrap();
            let suite = crypto.get(CRYPTO_KIND_VLD0).unwrap();
            let keys = suite.generate_keypair();
            let signature = suite.sign(&keys.key(), &keys.secret(), b"fixture").unwrap();
            assert!(suite.verify(&keys.key(), b"fixture", &signature).unwrap());
            assert!(!suite.verify(&keys.key(), b"changed", &signature).unwrap());
        }
        assert_eq!(engine.read().await.unwrap(), None);
        engine.create().await.unwrap();
        assert!(matches!(engine.create().await, Err(Error::Exists)));
        engine.edit("offline first").await.unwrap();
        engine.edit("committed 🌲").await.unwrap();
        let pending = engine.table.load(PENDING, NOTE).await.unwrap().unwrap();
        assert_eq!(engine.pending_revision_count().await.unwrap(), 3);
        let abandoned = engine.table.transact();
        abandoned
            .store(SNAPSHOT, NOTE, b"uncommitted")
            .await
            .unwrap();
        abandoned
            .store(PENDING, NOTE, b"uncommitted")
            .await
            .unwrap();
        abandoned.rollback();
        assert_eq!(
            engine.table.load(PENDING, NOTE).await.unwrap(),
            Some(pending)
        );
        let contender = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "tests::reopen_keeps_latest_snapshot_and_pending_token",
            ])
            .env("VEISPACE_CONTENDER", "1")
            .status()
            .unwrap();
        assert!(contender.success());
        // Terminate after success without running destructors or Veilid shutdown.
        std::process::exit(0);
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod durability_tests;

#[cfg(test)]
mod authority_transcript_tests;

#[cfg(test)]
mod authority_window;

#[cfg(test)]
mod recovery_vectors;

#[cfg(test)]
mod identity_candidate;

#[cfg(test)]
mod space_candidate;

#[cfg(test)]
mod crypto_candidate;

#[cfg(test)]
mod publication_candidate;

// Public DNS records captured on 2026-12-13. Never used for actual routing.
#[cfg(all(test, not(target_arch = "wasm32")))]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn captured_bootstrap_records_match_pinned_keys() {
    let root = tempfile::tempdir().unwrap();
    let mut cfg = VeilidConfig::new(
        "VeiSpaceKeys",
        "VeiSpace",
        "org",
        root.path().to_str(),
        None,
    );
    cfg.namespace = "key_probe".into();
    cfg.protected_store.always_use_insecure_storage = true;
    let keys = cfg.network.routing_table.bootstrap_keys.clone();
    let engine = Engine::open(cfg).await.unwrap();
    {
        let crypto = engine.api.crypto().unwrap();
        let suite = crypto.get(CRYPTO_KIND_VLD0).unwrap();
        for record in include_str!("../../../tests/bootstrap-v1-20261213.txt").lines() {
            let (prefix, signature) = record.split_at(record.rfind('|').unwrap() + 1);
            let signature = signature.parse::<veilid_core::Signature>().unwrap();
            let verifies = |data: &str| {
                keys.iter()
                    .any(|key| suite.verify(key, data.as_bytes(), &signature).unwrap())
            };
            assert!(verifies(prefix));
            assert!(!verifies(&prefix.replace("T5150", "T5151")));
        }
    }
    engine.shutdown().await;
}
