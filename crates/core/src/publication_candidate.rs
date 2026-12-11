//! Local candidate only: no registered wire format or network sender.
use super::*;
use crate::authority_window::{Admission, AuthorityWindow};
use veilid_core::{CryptoSystem, KeyPair, Nonce, PublicKey, SharedSecret, Signature};

const CHUNK: usize = 256;
const MAX: usize = 4096;
const SLOT: &[u8] = b"fixture-encrypted-outbox-v1";

struct Authority {
    scope: [u8; 32],
    admin: PublicKey,
    head: [u8; 32],
    sequence: u64,
    window: AuthorityWindow,
    blocked: bool,
}

fn transfer_bytes(
    scope: [u8; 32],
    parent: [u8; 32],
    seq: u64,
    next: &PublicKey,
    domain: &str,
) -> Vec<u8> {
    let mut bytes = Vec::new();
    ciborium::into_writer(&(domain, scope, parent, seq, next.to_string()), &mut bytes).unwrap();
    bytes
}

impl Authority {
    fn new(scope: [u8; 32], admin: PublicKey, head: [u8; 32]) -> Self {
        Self {
            scope,
            admin,
            head,
            sequence: 0,
            window: AuthorityWindow::new(head, 0, 32),
            blocked: false,
        }
    }

    fn transfer(
        &mut self,
        suite: &dyn CryptoSystem,
        next: &PublicKey,
        proof: &Signature,
        acceptance: &Signature,
    ) -> bool {
        if self.blocked {
            return false;
        }
        let Some(seq) = self.sequence.checked_add(1) else {
            return false;
        };
        let body = transfer_bytes(self.scope, self.head, seq, next, "fixture.transfer");
        let accept = transfer_bytes(self.scope, self.head, seq, next, "fixture.accept");
        if next == &self.admin
            || !suite.verify(&self.admin, &body, proof).unwrap_or(false)
            || !suite.verify(next, &accept, acceptance).unwrap_or(false)
        {
            return false;
        }
        let digest = suite
            .generate_hash(&body)
            .ref_value()
            .as_ref()
            .try_into()
            .unwrap();
        if self.window.admit(digest, self.head, seq) != Ok(Admission::Accepted) {
            self.blocked = true;
            return false;
        }
        self.head = digest;
        self.sequence = seq;
        self.admin = next.clone();
        true
    }

    fn permits(&self, publisher: &PublicKey) -> bool {
        !self.blocked && publisher == &self.admin
    }
}

// Typed local record, not a peer decoder. Signature covers all chunk bytes and nonces.
type Chunk = (Nonce, Vec<u8>);
type Record = (Vec<Chunk>, Signature);
fn manifest(authority: &Authority, chunks: &[Chunk]) -> Vec<u8> {
    let mut bytes = Vec::new();
    ciborium::into_writer(
        &(
            "fixture.outbox",
            authority.scope,
            authority.head,
            authority.sequence,
            chunks,
        ),
        &mut bytes,
    )
    .unwrap();
    bytes
}
fn aad(authority: &Authority, index: usize) -> Vec<u8> {
    let mut bytes = Vec::new();
    ciborium::into_writer(
        &(
            "fixture.chunk",
            authority.scope,
            authority.head,
            authority.sequence,
            index,
        ),
        &mut bytes,
    )
    .unwrap();
    bytes
}
fn seal(
    suite: &dyn CryptoSystem,
    authority: &Authority,
    signer: &KeyPair,
    key: &SharedSecret,
    content: &[u8],
) -> Option<Record> {
    if !authority.permits(&signer.key()) || content.is_empty() || content.len() > MAX {
        return None;
    }
    let mut chunks = Vec::new();
    for (index, part) in content.chunks(CHUNK).enumerate() {
        let nonce = suite.random_nonce();
        let ciphertext = suite
            .encrypt_aead(part, &nonce, key, Some(&aad(authority, index)))
            .ok()?;
        chunks.push((nonce, ciphertext));
    }
    let signature = suite
        .sign(
            &signer.key(),
            &signer.secret(),
            &manifest(authority, &chunks),
        )
        .ok()?;
    Some((chunks, signature))
}
fn open(
    suite: &dyn CryptoSystem,
    authority: &Authority,
    key: &SharedSecret,
    record: &Record,
) -> Option<Vec<u8>> {
    let (chunks, signature) = record;
    if authority.blocked
        || chunks.is_empty()
        || chunks.len() > MAX / CHUNK
        || chunks.iter().any(|(_, bytes)| bytes.len() > CHUNK + 16)
    {
        return None;
    }
    if !suite
        .verify(&authority.admin, &manifest(authority, chunks), signature)
        .ok()?
    {
        return None;
    }
    let mut content = Vec::new();
    for (index, (nonce, bytes)) in chunks.iter().enumerate() {
        let part = suite
            .decrypt_aead(bytes, nonce, key, Some(&aad(authority, index)))
            .ok()?;
        if part.is_empty()
            || part.len() > CHUNK
            || (index + 1 < chunks.len() && part.len() != CHUNK)
        {
            return None;
        }
        content.extend(part);
    }
    Some(content)
}

#[cfg(target_arch = "wasm32")]
use wasm_bindgen_test::wasm_bindgen_test;

#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test)]
#[cfg_attr(not(target_arch = "wasm32"), tokio::test)]
async fn encrypted_outbox_restart_and_authority_gate() {
    #[cfg(not(target_arch = "wasm32"))]
    let dir = tempfile::tempdir().unwrap();
    #[cfg(not(target_arch = "wasm32"))]
    let mut config = VeilidConfig::new(
        "VeiSpaceOutboxFixture",
        "VeiSpace",
        "org",
        dir.path().to_str(),
        None,
    );
    #[cfg(target_arch = "wasm32")]
    let mut config = VeilidConfig {
        program_name: "VeiSpaceOutboxFixture".into(),
        ..VeilidConfig::default()
    };
    config.namespace = "veispace_outbox_fixture".into();
    #[cfg(not(target_arch = "wasm32"))]
    {
        config.protected_store.always_use_insecure_storage = true;
    }
    let mut engine = Engine::open(config.clone()).await.unwrap();
    engine.create().await.unwrap();
    let text = "x".repeat(700);
    engine.edit(&text).await.unwrap();
    let pending = engine.recover_pending_revision(1).await.unwrap().unwrap();
    assert_eq!(pending, text);
    let (authority, key, record) = {
        let crypto = engine.api.crypto().unwrap();
        let suite = crypto.get(CRYPTO_KIND_VLD0).unwrap();
        let admin = suite.generate_keypair();
        let next = suite.generate_keypair();
        let mut authority = Authority::new([1; 32], admin.key(), [2; 32]);
        let body = transfer_bytes(
            authority.scope,
            authority.head,
            1,
            &next.key(),
            "fixture.transfer",
        );
        let accept = transfer_bytes(
            authority.scope,
            authority.head,
            1,
            &next.key(),
            "fixture.accept",
        );
        let proof = suite.sign(&admin.key(), &admin.secret(), &body).unwrap();
        let acceptance = suite.sign(&next.key(), &next.secret(), &accept).unwrap();
        assert!(!authority.transfer(&*suite, &next.key(), &proof, &proof));
        assert!(authority.transfer(&*suite, &next.key(), &proof, &acceptance));
        assert!(!authority.transfer(&*suite, &next.key(), &proof, &acceptance));
        let key = suite.random_shared_secret();
        assert!(seal(&*suite, &authority, &admin, &key, pending.as_bytes()).is_none());
        let record = seal(&*suite, &authority, &next, &key, pending.as_bytes()).unwrap();
        assert_eq!(record.0.len(), 3);
        assert!(open(&*suite, &authority, &suite.random_shared_secret(), &record).is_none());
        (authority, key, record)
    };
    engine
        .table
        .store_json(SNAPSHOT, SLOT, &record)
        .await
        .unwrap();
    engine.shutdown().await;
    let engine = Engine::open(config).await.unwrap();
    let mut recovered: Record = engine
        .table
        .load_json(SNAPSHOT, SLOT)
        .await
        .unwrap()
        .unwrap();
    {
        let crypto = engine.api.crypto().unwrap();
        let suite = crypto.get(CRYPTO_KIND_VLD0).unwrap();
        assert_eq!(
            open(&*suite, &authority, &key, &recovered).unwrap(),
            text.as_bytes()
        );
        recovered.0.swap(0, 1);
        assert!(open(&*suite, &authority, &key, &recovered).is_none());
        recovered.0.swap(0, 1);
        let mut authority = authority;
        authority.blocked = true;
        assert!(open(&*suite, &authority, &key, &recovered).is_none());
    }
    assert_eq!(engine.pending_revision_count().await.unwrap(), 2);
    assert_eq!(
        engine.recover_pending_revision(1).await.unwrap().as_deref(),
        Some(text.as_str())
    );
    engine.table.delete(SNAPSHOT, SLOT).await.unwrap();
    engine.shutdown().await;
}
