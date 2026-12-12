//! Local candidate only: no registered wire format or network sender.
use super::*;
use crate::authority_window::{Admission, AuthorityWindow};
use veilid_core::{
    BareSharedSecret, CryptoSystem, KeyPair, Nonce, PublicKey, SharedSecret, Signature,
};

const CHUNK: usize = 256;
const MAX: usize = 4096;
const STATE: &[u8] = b"fixture-authority-state-v1";
const EPOCH_SLOT: &str = "fixture_epoch_v1";
type Evidence = (PublicKey, Signature, Signature);
type State = (PublicKey, Vec<Evidence>);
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

// Candidate identity registry for one trusted identity administrator. Each
// operation binds its predecessor, sequence, target and identity scope.
struct DeviceRegistry {
    admin: PublicKey,
    head: String,
    sequence: u64,
    active: Vec<PublicKey>,
    seen: Vec<PublicKey>,
}

impl DeviceRegistry {
    fn new(admin: PublicKey) -> Self {
        Self {
            head: admin.to_string(),
            active: vec![admin.clone()],
            seen: vec![admin.clone()],
            admin,
            sequence: 0,
        }
    }

    fn body(&self, target: &PublicKey, revoke: bool) -> Vec<u8> {
        let mut bytes = Vec::new();
        ciborium::into_writer(
            &(
                "fixture.registry.v1",
                self.admin.to_string(),
                &self.head,
                self.sequence + 1,
                target.to_string(),
                revoke,
            ),
            &mut bytes,
        )
        .unwrap();
        bytes
    }

    fn apply(
        &mut self,
        suite: &dyn CryptoSystem,
        target: &PublicKey,
        revoke: bool,
        proof: &Signature,
    ) -> bool {
        if self.sequence >= 32 || target == &self.admin {
            return false;
        }
        let body = self.body(target, revoke);
        if !suite.verify(&self.admin, &body, proof).unwrap_or(false) {
            return false;
        }
        if revoke {
            if !self.active.contains(target) {
                return false;
            }
            self.active.retain(|key| key != target);
        } else {
            if self.seen.contains(target) || self.seen.len() >= 32 {
                return false;
            }
            self.active.push(target.clone());
            self.seen.push(target.clone());
        }
        self.head = suite.generate_hash(&body).to_string();
        self.sequence += 1;
        true
    }
}

type RegistryEvidence = (PublicKey, bool, Signature);
type RegistryState = (PublicKey, Vec<RegistryEvidence>);
const REGISTRY_SLOT: &[u8] = b"fixture-registry-history-v1";

fn restore_registry(
    suite: &dyn CryptoSystem,
    genesis: &PublicKey,
    state: &RegistryState,
) -> Option<DeviceRegistry> {
    if &state.0 != genesis || state.1.len() > 32 {
        return None;
    }
    let mut registry = DeviceRegistry::new(genesis.clone());
    for (target, revoke, proof) in &state.1 {
        if !registry.apply(suite, target, *revoke, proof) {
            return None;
        }
    }
    Some(registry)
}

// A registry change invalidates the previously activated epoch. Revoking the
// designated Space administrator blocks rotation; no implicit successor.
fn registry_permits(
    authority: &Authority,
    registry: &DeviceRegistry,
    activated_head: &str,
    publisher: &PublicKey,
) -> bool {
    registry.head == activated_head
        && registry.active.contains(publisher)
        && registry.active.contains(&authority.admin)
        && authority.permits(publisher)
}

// Replay from an independently trusted genesis, never from a cached head.
fn restore(suite: &dyn CryptoSystem, genesis: &PublicKey, state: &State) -> Option<Authority> {
    if &state.0 != genesis || state.1.len() > 32 {
        return None;
    }
    let mut authority = Authority::new([1; 32], genesis.clone(), [2; 32]);
    for (next, proof, acceptance) in &state.1 {
        if !authority.transfer(suite, next, proof, acceptance) {
            return None;
        }
    }
    Some(authority)
}

async fn recover(engine: &Engine, genesis: &PublicKey) -> Option<Vec<u8>> {
    let state: State = engine.table.load_json(SNAPSHOT, STATE).await.ok()??;
    let record: Record = engine.table.load_json(SNAPSHOT, SLOT).await.ok()??;
    let secret = zeroize::Zeroizing::new(
        engine
            .api
            .protected_store()
            .ok()?
            .load_user_secret(EPOCH_SLOT)
            .ok()??,
    );
    if secret.len() != 32 {
        return None;
    }
    let key = SharedSecret::new(CRYPTO_KIND_VLD0, BareSharedSecret::new(secret.as_slice()));
    let crypto = engine.api.crypto().ok()?;
    let suite = crypto.get(CRYPTO_KIND_VLD0)?;
    let authority = restore(&*suite, genesis, &state)?;
    let committed: String = engine.table.load_json(SNAPSHOT, ACTIVATION).await.ok()??;
    if committed != activation(&*suite, &state, &key) {
        return None;
    }
    open(&*suite, &authority, &key, &record)
}

// A local activation commitment binds the exact authority evidence and epoch.
// This detects mixed writes, not rollback of an entire consistent generation.
const ACTIVATION: &[u8] = b"fixture-activation-v1";

fn activation(suite: &dyn CryptoSystem, state: &State, key: &SharedSecret) -> String {
    let mut bytes = zeroize::Zeroizing::new(Vec::new());
    let bare = key.ref_value();
    let secret: &[u8] = bare.as_ref();
    ciborium::into_writer(&("fixture.activation", state, secret), &mut *bytes).unwrap();
    suite.generate_hash(&bytes).to_string()
}

// Two bounded generation slots. The active pointer is written last; a known
// minimum generation is supplied by the caller, not inferred from storage.
const ACTIVE: &[u8] = b"fixture-active-generation";
const NEXT_STATE: &[u8] = b"fixture-authority-state-v2";
const NEXT_RECORD: &[u8] = b"fixture-encrypted-outbox-v2";
const NEXT_ACTIVATION: &[u8] = b"fixture-activation-v2";
const NEXT_SECRET: &str = "fixture_epoch_v2";

async fn recover_generation(engine: &Engine, genesis: &PublicKey, minimum: u8) -> Option<Vec<u8>> {
    let generation: u8 = engine.table.load_json(SNAPSHOT, ACTIVE).await.ok()??;
    if generation < minimum {
        return None;
    }
    if generation == 1 {
        return recover(engine, genesis).await;
    }
    if generation != 2 {
        return None;
    }
    let state: State = engine.table.load_json(SNAPSHOT, NEXT_STATE).await.ok()??;
    let record: Record = engine.table.load_json(SNAPSHOT, NEXT_RECORD).await.ok()??;
    let commitment: String = engine
        .table
        .load_json(SNAPSHOT, NEXT_ACTIVATION)
        .await
        .ok()??;
    let secret = zeroize::Zeroizing::new(
        engine
            .api
            .protected_store()
            .ok()?
            .load_user_secret(NEXT_SECRET)
            .ok()??,
    );
    if secret.len() != 32 || state.1.len() != 2 {
        return None;
    }
    let key = SharedSecret::new(CRYPTO_KIND_VLD0, BareSharedSecret::new(secret.as_slice()));
    let crypto = engine.api.crypto().ok()?;
    let suite = crypto.get(CRYPTO_KIND_VLD0)?;
    let authority = restore(&*suite, genesis, &state)?;
    if commitment != activation(&*suite, &state, &key) {
        return None;
    }
    open(&*suite, &authority, &key, &record)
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
    let (genesis, state, record, commitment, original_key, next_admin) = {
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
        engine
            .api
            .protected_store()
            .unwrap()
            .save_user_secret(EPOCH_SLOT, key.ref_value().as_ref())
            .unwrap();
        let genesis = admin.key();
        let state = (genesis.clone(), vec![(next.key(), proof, acceptance)]);
        let commitment = activation(&*suite, &state, &key);
        (genesis, state, record, commitment, key, next)
    };
    assert!(recover(&engine, &genesis).await.is_none());
    engine
        .table
        .store_json(SNAPSHOT, STATE, &state)
        .await
        .unwrap();
    engine
        .table
        .store_json(SNAPSHOT, SLOT, &record)
        .await
        .unwrap();
    assert!(recover(&engine, &genesis).await.is_none());
    engine
        .table
        .store_json(SNAPSHOT, ACTIVATION, &commitment)
        .await
        .unwrap();
    engine.shutdown().await;
    let engine = Engine::open(config.clone()).await.unwrap();
    assert_eq!(recover(&engine, &genesis).await.unwrap(), text.as_bytes());
    // Simulate a replacement epoch written before activation. Never open the
    // old record with a mixed generation, and never delete the pending edit.
    let replacement = {
        let crypto = engine.api.crypto().unwrap();
        let suite = crypto.get(CRYPTO_KIND_VLD0).unwrap();
        suite.random_shared_secret()
    };
    engine
        .api
        .protected_store()
        .unwrap()
        .save_user_secret(EPOCH_SLOT, replacement.ref_value().as_ref())
        .unwrap();
    assert!(recover(&engine, &genesis).await.is_none());
    // Recover the original key only in this synthetic test via a separate
    // saved fixture value; production needs generation-specific secret slots.
    engine
        .api
        .protected_store()
        .unwrap()
        .save_user_secret(EPOCH_SLOT, original_key.ref_value().as_ref())
        .unwrap();
    assert_eq!(recover(&engine, &genesis).await.unwrap(), text.as_bytes());
    let mut recovered: Record = engine
        .table
        .load_json(SNAPSHOT, SLOT)
        .await
        .unwrap()
        .unwrap();
    recovered.0.swap(0, 1);
    engine
        .table
        .store_json(SNAPSHOT, SLOT, &recovered)
        .await
        .unwrap();
    assert!(recover(&engine, &genesis).await.is_none());
    engine
        .table
        .store_json(SNAPSHOT, SLOT, &record)
        .await
        .unwrap();
    let mut invalid = state.clone();
    invalid.1[0].2 = invalid.1[0].1.clone();
    engine
        .table
        .store_json(SNAPSHOT, STATE, &invalid)
        .await
        .unwrap();
    assert!(recover(&engine, &genesis).await.is_none());
    engine
        .table
        .store_json(SNAPSHOT, STATE, &state)
        .await
        .unwrap();
    assert_eq!(recover(&engine, &genesis).await.unwrap(), text.as_bytes());
    // Stage a replacement generation without overwriting the active secret.
    engine
        .table
        .store_json(SNAPSHOT, ACTIVE, &1u8)
        .await
        .unwrap();
    let (new_state, new_record, new_commitment) = {
        let crypto = engine.api.crypto().unwrap();
        let suite = crypto.get(CRYPTO_KIND_VLD0).unwrap();
        let mut authority = restore(&*suite, &genesis, &state).unwrap();
        let successor = suite.generate_keypair();
        let body = transfer_bytes(
            authority.scope,
            authority.head,
            2,
            &successor.key(),
            "fixture.transfer",
        );
        let accept = transfer_bytes(
            authority.scope,
            authority.head,
            2,
            &successor.key(),
            "fixture.accept",
        );
        let proof = suite
            .sign(&next_admin.key(), &next_admin.secret(), &body)
            .unwrap();
        let acceptance = suite
            .sign(&successor.key(), &successor.secret(), &accept)
            .unwrap();
        assert!(authority.transfer(&*suite, &successor.key(), &proof, &acceptance));
        let key = suite.random_shared_secret();
        assert!(seal(&*suite, &authority, &next_admin, &key, text.as_bytes()).is_none());
        assert!(open(&*suite, &authority, &key, &record).is_none());
        let new_record = seal(&*suite, &authority, &successor, &key, text.as_bytes()).unwrap();
        assert!(open(&*suite, &authority, &original_key, &new_record).is_none());
        let mut new_state = state.clone();
        new_state.1.push((successor.key(), proof, acceptance));
        let commitment = activation(&*suite, &new_state, &key);
        engine
            .api
            .protected_store()
            .unwrap()
            .save_user_secret(NEXT_SECRET, key.ref_value().as_ref())
            .unwrap();
        (new_state, new_record, commitment)
    };
    assert_eq!(
        recover_generation(&engine, &genesis, 1).await.unwrap(),
        text.as_bytes()
    );
    // Once a newer authority is known, the old generation cannot be used.
    assert!(recover_generation(&engine, &genesis, 2).await.is_none());
    engine
        .table
        .store_json(SNAPSHOT, NEXT_STATE, &new_state)
        .await
        .unwrap();
    engine
        .table
        .store_json(SNAPSHOT, NEXT_RECORD, &new_record)
        .await
        .unwrap();
    engine
        .table
        .store_json(SNAPSHOT, NEXT_ACTIVATION, &new_commitment)
        .await
        .unwrap();
    assert!(recover_generation(&engine, &genesis, 2).await.is_none());
    engine
        .table
        .store_json(SNAPSHOT, ACTIVE, &2u8)
        .await
        .unwrap();
    assert_eq!(
        recover_generation(&engine, &genesis, 2).await.unwrap(),
        text.as_bytes()
    );
    engine.shutdown().await;
    let engine = Engine::open(config).await.unwrap();
    assert_eq!(
        recover_generation(&engine, &genesis, 2).await.unwrap(),
        text.as_bytes()
    );
    engine
        .table
        .store_json(SNAPSHOT, ACTIVE, &1u8)
        .await
        .unwrap();
    assert!(recover_generation(&engine, &genesis, 2).await.is_none());
    engine
        .table
        .store_json(SNAPSHOT, ACTIVE, &2u8)
        .await
        .unwrap();
    engine
        .api
        .protected_store()
        .unwrap()
        .remove_user_secret(NEXT_SECRET)
        .unwrap();
    assert!(recover_generation(&engine, &genesis, 2).await.is_none());
    for slot in [ACTIVE, NEXT_STATE, NEXT_RECORD, NEXT_ACTIVATION] {
        engine.table.delete(SNAPSHOT, slot).await.unwrap();
    }
    engine
        .api
        .protected_store()
        .unwrap()
        .remove_user_secret(EPOCH_SLOT)
        .unwrap();
    assert!(recover(&engine, &genesis).await.is_none());
    engine.table.delete(SNAPSHOT, STATE).await.unwrap();
    assert_eq!(engine.pending_revision_count().await.unwrap(), 2);
    assert_eq!(
        engine.recover_pending_revision(1).await.unwrap().as_deref(),
        Some(text.as_str())
    );
    engine.table.delete(SNAPSHOT, SLOT).await.unwrap();
    engine.table.delete(SNAPSHOT, ACTIVATION).await.unwrap();
    engine.shutdown().await;
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test)]
#[cfg_attr(not(target_arch = "wasm32"), tokio::test)]
async fn signed_registry_revocation_gates_epoch_publication() {
    #[cfg(not(target_arch = "wasm32"))]
    let dir = tempfile::tempdir().unwrap();
    #[cfg(not(target_arch = "wasm32"))]
    let mut config = VeilidConfig::new(
        "VeiSpaceRegistryFixture",
        "VeiSpace",
        "org",
        dir.path().to_str(),
        None,
    );
    #[cfg(target_arch = "wasm32")]
    let mut config = VeilidConfig {
        program_name: "VeiSpaceRegistryFixture".into(),
        ..VeilidConfig::default()
    };
    config.namespace = "veispace_registry_fixture".into();
    #[cfg(not(target_arch = "wasm32"))]
    {
        config.protected_store.always_use_insecure_storage = true;
    }
    let mut engine = Engine::open(config.clone()).await.unwrap();
    engine.create().await.unwrap();
    engine.edit("retained local edit").await.unwrap();
    let (genesis, state, revoked_admin) = {
        let crypto = engine.api.crypto().unwrap();
        let suite = crypto.get(CRYPTO_KIND_VLD0).unwrap();
        let identity = suite.generate_keypair();
        let admin = suite.generate_keypair();
        let reader = suite.generate_keypair();
        let mut registry = DeviceRegistry::new(identity.key());
        let mut history = Vec::new();
        for device in [&admin, &reader] {
            let body = registry.body(&device.key(), false);
            let proof = suite
                .sign(&identity.key(), &identity.secret(), &body)
                .unwrap();
            assert!(registry.apply(&*suite, &device.key(), false, &proof));
            assert!(!registry.apply(&*suite, &device.key(), false, &proof));
            history.push((device.key(), false, proof));
        }
        let authority = Authority::new([1; 32], admin.key(), [2; 32]);
        let old_head = registry.head.clone();
        let old_key = suite.random_shared_secret();
        assert!(registry_permits(
            &authority,
            &registry,
            &old_head,
            &admin.key()
        ));
        let old_record = seal(&*suite, &authority, &admin, &old_key, b"local edit").unwrap();
        let body = registry.body(&reader.key(), true);
        let forged = suite.sign(&reader.key(), &reader.secret(), &body).unwrap();
        assert!(!registry.apply(&*suite, &reader.key(), true, &forged));
        let proof = suite
            .sign(&identity.key(), &identity.secret(), &body)
            .unwrap();
        assert!(registry.apply(&*suite, &reader.key(), true, &proof));
        assert!(!registry.apply(&*suite, &reader.key(), true, &proof));
        history.push((reader.key(), true, proof));
        assert!(!registry_permits(
            &authority,
            &registry,
            &old_head,
            &admin.key()
        ));
        let new_key = suite.random_shared_secret();
        let new_head = registry.head.clone();
        assert!(registry_permits(
            &authority,
            &registry,
            &new_head,
            &admin.key()
        ));
        assert!(!registry.active.contains(&reader.key()));
        assert!(open(&*suite, &authority, &new_key, &old_record).is_none());
        let body = registry.body(&admin.key(), true);
        let proof = suite
            .sign(&identity.key(), &identity.secret(), &body)
            .unwrap();
        assert!(registry.apply(&*suite, &admin.key(), true, &proof));
        history.push((admin.key(), true, proof));
        assert!(!registry_permits(
            &authority,
            &registry,
            &registry.head,
            &admin.key()
        ));
        assert!(!registry_permits(
            &authority,
            &registry,
            &registry.head,
            &identity.key()
        ));
        let genesis = identity.key();
        let state = (genesis.clone(), history);
        (genesis, state, admin.key())
    };
    engine
        .table
        .store_json(SNAPSHOT, REGISTRY_SLOT, &state)
        .await
        .unwrap();
    engine.shutdown().await;
    let engine = Engine::open(config).await.unwrap();
    {
        let crypto = engine.api.crypto().unwrap();
        let suite = crypto.get(CRYPTO_KIND_VLD0).unwrap();
        let loaded: RegistryState = engine
            .table
            .load_json(SNAPSHOT, REGISTRY_SLOT)
            .await
            .unwrap()
            .unwrap();
        let registry = restore_registry(&*suite, &genesis, &loaded).unwrap();
        let authority = Authority::new([1; 32], revoked_admin.clone(), [2; 32]);
        assert!(!registry_permits(
            &authority,
            &registry,
            &registry.head,
            &revoked_admin
        ));
        let mut invalid = loaded.clone();
        invalid.1.swap(0, 1);
        assert!(restore_registry(&*suite, &genesis, &invalid).is_none());
        assert!(restore_registry(&*suite, &revoked_admin, &loaded).is_none());
        let mut blocked = authority;
        blocked.blocked = true;
        assert!(!blocked.permits(&revoked_admin));
    }
    engine.table.delete(SNAPSHOT, REGISTRY_SLOT).await.unwrap();
    assert_eq!(engine.pending_revision_count().await.unwrap(), 2);
    assert_eq!(
        engine.recover_pending_revision(1).await.unwrap().as_deref(),
        Some("retained local edit")
    );
    engine.shutdown().await;
}
