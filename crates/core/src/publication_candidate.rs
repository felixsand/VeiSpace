//! Local candidate only: no registered wire format or network sender.
use super::*;
use crate::authority_window::{Admission, AuthorityWindow};
use veilid_core::{
    BareSharedSecret, BareSignature, CryptoSystem, KeyPair, Nonce, PublicKey, SharedSecret,
    Signature,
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

// A single-identity activation fixture. Registry replay defines the recipient
// order and membership. A multi-identity Space will also need Space grants.
#[derive(Clone)]
struct RegistryActivation {
    registry_head: String,
    recipients: Vec<PublicKey>,
    proof: Signature,
}

type RegistryActivationEvidence = (String, Vec<PublicKey>, Signature);
// Deterministic CBOR [1, bstr(24), bstr(48), bstr(64)].
// Fixed headers allow validation before copying any untrusted field.
fn encode_envelope(nonce: &Nonce, wrapped: &[u8], proof: &Signature) -> Vec<u8> {
    let mut wire = vec![0x84, 1, 0x58, 24];
    wire.extend_from_slice(nonce.as_ref());
    wire.extend_from_slice(&[0x58, 48]);
    wire.extend_from_slice(wrapped);
    wire.extend_from_slice(&[0x58, 64]);
    wire.extend_from_slice(proof.ref_value().as_ref());
    wire
}

fn decode_envelope(wire: &[u8]) -> Option<(Nonce, &[u8], Signature)> {
    if wire.len() != 144
        || wire[..4] != [0x84, 1, 0x58, 24]
        || wire[28..30] != [0x58, 48]
        || wire[78..80] != [0x58, 64]
    {
        return None;
    }
    Some((
        Nonce::new(&wire[4..28]),
        &wire[30..78],
        Signature::new(CRYPTO_KIND_VLD0, BareSignature::new(&wire[80..])),
    ))
}

const REGISTRY_ACTIVATION: &[u8] = b"fixture-registry-activation-v1";

fn registry_activation_bytes(
    authority: &Authority,
    registry_head: &str,
    recipients: &[PublicKey],
    key_digest: &str,
) -> Vec<u8> {
    let mut bytes = Vec::new();
    ciborium::into_writer(
        &(
            "fixture.registry-activation.v1",
            authority.scope,
            authority.head,
            authority.admin.to_string(),
            registry_head,
            recipients,
            key_digest,
        ),
        &mut bytes,
    )
    .unwrap();
    bytes
}

impl RegistryActivation {
    fn issue(
        suite: &dyn CryptoSystem,
        authority: &Authority,
        registry: &DeviceRegistry,
        publisher: &KeyPair,
        key: &SharedSecret,
    ) -> Option<Self> {
        if !authority.permits(&publisher.key()) || !registry.active.contains(&publisher.key()) {
            return None;
        }
        let key_digest = suite.generate_hash(key.ref_value().as_ref()).to_string();
        let body =
            registry_activation_bytes(authority, &registry.head, &registry.active, &key_digest);
        let proof = suite
            .sign(&publisher.key(), &publisher.secret(), &body)
            .ok()?;
        Some(Self {
            registry_head: registry.head.clone(),
            recipients: registry.active.clone(),
            proof,
        })
    }

    fn permits(
        &self,
        suite: &dyn CryptoSystem,
        authority: &Authority,
        registry: &DeviceRegistry,
        publisher: &PublicKey,
        key: &SharedSecret,
    ) -> bool {
        if !authority.permits(publisher)
            || !registry.active.contains(publisher)
            || self.registry_head != registry.head
            || self.recipients != registry.active
        {
            return false;
        }
        let key_digest = suite.generate_hash(key.ref_value().as_ref()).to_string();
        let body = registry_activation_bytes(
            authority,
            &self.registry_head,
            &self.recipients,
            &key_digest,
        );
        suite.verify(publisher, &body, &self.proof).unwrap_or(false)
    }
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
    // Stage the public evidence and active pointer in one TableStore transaction.
    // The generation-specific secret is separate and must read back before commit.
    let protected = engine.api.protected_store().unwrap();
    let secret = zeroize::Zeroizing::new(protected.load_user_secret(NEXT_SECRET).unwrap().unwrap());
    assert_eq!(secret.len(), 32);
    {
        let crypto = engine.api.crypto().unwrap();
        let suite = crypto.get(CRYPTO_KIND_VLD0).unwrap();
        let key = SharedSecret::new(CRYPTO_KIND_VLD0, BareSharedSecret::new(secret.as_slice()));
        let authority = restore(&*suite, &genesis, &new_state).unwrap();
        assert_eq!(new_commitment, activation(&*suite, &new_state, &key));
        assert_eq!(
            open(&*suite, &authority, &key, &new_record).unwrap(),
            text.as_bytes()
        );
    }
    let stage = || async {
        let tx = engine.table.transact();
        tx.store_json(SNAPSHOT, NEXT_STATE, &new_state)
            .await
            .unwrap();
        tx.store_json(SNAPSHOT, NEXT_RECORD, &new_record)
            .await
            .unwrap();
        tx.store_json(SNAPSHOT, NEXT_ACTIVATION, &new_commitment)
            .await
            .unwrap();
        tx.store_json(SNAPSHOT, ACTIVE, &2u8).await.unwrap();
        tx
    };
    stage().await.rollback();
    assert_eq!(
        recover_generation(&engine, &genesis, 1).await.unwrap(),
        text.as_bytes()
    );
    assert!(recover_generation(&engine, &genesis, 2).await.is_none());
    assert!(engine
        .table
        .load(SNAPSHOT, NEXT_RECORD)
        .await
        .unwrap()
        .is_none());
    stage().await.commit().await.unwrap();
    drop(protected);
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
    let (genesis, state, revoked_admin, activation, epoch_key) = {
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
        let old_key = suite.random_shared_secret();
        let old_activation =
            RegistryActivation::issue(&*suite, &authority, &registry, &admin, &old_key).unwrap();
        assert!(old_activation.permits(&*suite, &authority, &registry, &admin.key(), &old_key));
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
        assert!(!old_activation.permits(&*suite, &authority, &registry, &admin.key(), &old_key));
        let new_key = suite.random_shared_secret();
        let activation =
            RegistryActivation::issue(&*suite, &authority, &registry, &admin, &new_key).unwrap();
        assert!(activation.permits(&*suite, &authority, &registry, &admin.key(), &new_key));
        assert!(!activation.recipients.contains(&reader.key()));
        assert!(!activation.permits(&*suite, &authority, &registry, &admin.key(), &old_key));
        assert!(!activation.permits(&*suite, &authority, &registry, &identity.key(), &new_key));
        let other_space = Authority::new([3; 32], admin.key(), [2; 32]);
        assert!(!activation.permits(&*suite, &other_space, &registry, &admin.key(), &new_key));
        let mut tampered = activation.clone();
        tampered.recipients.push(reader.key());
        assert!(!tampered.permits(&*suite, &authority, &registry, &admin.key(), &new_key));
        let mut forged = old_activation.clone();
        forged.registry_head = activation.registry_head.clone();
        forged.recipients = activation.recipients.clone();
        assert!(!forged.permits(&*suite, &authority, &registry, &admin.key(), &new_key));
        assert!(open(&*suite, &authority, &new_key, &old_record).is_none());
        let body = registry.body(&admin.key(), true);
        let proof = suite
            .sign(&identity.key(), &identity.secret(), &body)
            .unwrap();
        assert!(registry.apply(&*suite, &admin.key(), true, &proof));
        history.push((admin.key(), true, proof));
        assert!(!activation.permits(&*suite, &authority, &registry, &admin.key(), &new_key));
        assert!(
            RegistryActivation::issue(&*suite, &authority, &registry, &admin, &new_key).is_none()
        );
        assert!(
            RegistryActivation::issue(&*suite, &authority, &registry, &identity, &new_key)
                .is_none()
        );
        let genesis = identity.key();
        let state = (genesis.clone(), history);
        (genesis, state, admin.key(), activation, new_key)
    };
    engine
        .table
        .store_json(SNAPSHOT, REGISTRY_SLOT, &state)
        .await
        .unwrap();
    engine
        .table
        .store_json(
            SNAPSHOT,
            REGISTRY_ACTIVATION,
            &(
                activation.registry_head,
                activation.recipients,
                activation.proof,
            ),
        )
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
        let (registry_head, recipients, proof): RegistryActivationEvidence = engine
            .table
            .load_json(SNAPSHOT, REGISTRY_ACTIVATION)
            .await
            .unwrap()
            .unwrap();
        let recovered = RegistryActivation {
            registry_head,
            recipients,
            proof,
        };
        assert!(!recovered.permits(&*suite, &authority, &registry, &revoked_admin, &epoch_key));
        let mut prior = loaded.clone();
        let _revocation = prior.1.pop().unwrap();
        let prior = restore_registry(&*suite, &genesis, &prior).unwrap();
        assert!(recovered.permits(&*suite, &authority, &prior, &revoked_admin, &epoch_key));
        let mut invalid = loaded.clone();
        invalid.1.swap(0, 1);
        assert!(restore_registry(&*suite, &genesis, &invalid).is_none());
        assert!(restore_registry(&*suite, &revoked_admin, &loaded).is_none());
        let mut blocked = authority;
        blocked.blocked = true;
        assert!(!recovered.permits(&*suite, &blocked, &prior, &revoked_admin, &epoch_key));
    }
    engine
        .table
        .delete(SNAPSHOT, REGISTRY_ACTIVATION)
        .await
        .unwrap();
    engine.table.delete(SNAPSHOT, REGISTRY_SLOT).await.unwrap();
    assert_eq!(engine.pending_revision_count().await.unwrap(), 2);
    assert_eq!(
        engine.recover_pending_revision(1).await.unwrap().as_deref(),
        Some("retained local edit")
    );
    engine.shutdown().await;
}

// Controlled transport. The caller supplies the trusted credential associations
// and authority. Each engine has its own persistent namespace.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test)]
#[cfg_attr(not(target_arch = "wasm32"), tokio::test)]
async fn offline_snapshot_exchange_and_revoked_retry() {
    #[cfg(not(target_arch = "wasm32"))]
    let dir = tempfile::tempdir().unwrap();
    #[cfg(not(target_arch = "wasm32"))]
    let mut sender_config = VeilidConfig::new(
        "VeiSpaceExchange",
        "VeiSpace",
        "org",
        dir.path().to_str(),
        None,
    );
    #[cfg(target_arch = "wasm32")]
    let mut sender_config = VeilidConfig {
        program_name: "VeiSpaceExchange".into(),
        ..VeilidConfig::default()
    };
    sender_config.namespace = "exchange_sender".into();
    #[cfg(not(target_arch = "wasm32"))]
    {
        sender_config.protected_store.always_use_insecure_storage = true;
    }
    let mut receiver_config = sender_config.clone();
    receiver_config.namespace = "exchange_receiver".into();
    let mut sender = Engine::open(sender_config.clone()).await.unwrap();
    sender.create().await.unwrap();
    sender.edit("offline 🌲").await.unwrap();
    sender.shutdown().await;
    let sender = Engine::open(sender_config.clone()).await.unwrap();
    let snapshot = sender.load_snapshot().await.unwrap().unwrap();
    let sender_api = sender.api.clone();
    let crypto = sender_api.crypto().unwrap();
    let suite = crypto.get(CRYPTO_KIND_VLD0).unwrap();
    let identity = suite.generate_keypair();
    let publisher = suite.generate_keypair();
    let recipient = suite.generate_keypair();
    let mut registry = DeviceRegistry::new(identity.key());
    let owner_link = suite
        .sign(
            &identity.key(),
            &identity.secret(),
            &registry.body(&publisher.key(), false),
        )
        .unwrap();
    assert!(registry.apply(&*suite, &publisher.key(), false, &owner_link));
    let authority = Authority::new([1; 32], publisher.key(), [2; 32]);
    let sender_dh = suite.generate_keypair();
    let receiver_dh = suite.generate_keypair();
    let mut offer = Vec::new();
    let expiry = 120u64;
    ciborium::into_writer(
        &(
            "fixture.invitation.offer",
            suite.random_nonce(),
            authority.scope,
            authority.head,
            publisher.key(),
            recipient.key(),
            sender_dh.key(),
            receiver_dh.key(),
            "reader",
            expiry,
        ),
        &mut offer,
    )
    .unwrap();
    let offer_proof = suite
        .sign(&publisher.key(), &publisher.secret(), &offer)
        .unwrap();
    assert!(suite
        .verify(&authority.admin, &offer, &offer_proof)
        .unwrap());

    // The fixture uses independent DH keys and an injected clock.
    let mut challenge_context = b"fixture.invitation.possession".to_vec();
    challenge_context.extend_from_slice(suite.generate_hash(&offer).ref_value().as_ref());
    let challenge = zeroize::Zeroizing::new(suite.random_bytes(32));
    let sender_secret = suite
        .generate_shared_secret(&receiver_dh.key(), &sender_dh.secret(), &challenge_context)
        .unwrap();
    let receiver_secret = suite
        .generate_shared_secret(&sender_dh.key(), &receiver_dh.secret(), &challenge_context)
        .unwrap();
    let nonce = suite.random_nonce();
    let encrypted = suite
        .encrypt_aead(&challenge, &nonce, &sender_secret, Some(&challenge_context))
        .unwrap();
    let returned = zeroize::Zeroizing::new(
        suite
            .decrypt_aead(
                &encrypted,
                &nonce,
                &receiver_secret,
                Some(&challenge_context),
            )
            .unwrap(),
    );
    let acceptance = |answer: &[u8]| {
        let mut bytes = Vec::new();
        ciborium::into_writer(
            &(
                "fixture.invitation.acceptance",
                &offer,
                suite.generate_hash(answer).to_string(),
            ),
            &mut bytes,
        )
        .unwrap();
        bytes
    };
    let proof = suite
        .sign(
            &recipient.key(),
            &recipient.secret(),
            &acceptance(&returned),
        )
        .unwrap();
    let expected = acceptance(&challenge);
    let valid = |time| time < expiry && suite.verify(&recipient.key(), &expected, &proof).unwrap();
    assert!(!valid(expiry));
    assert!(valid(expiry - 1));
    assert!(!suite.verify(&publisher.key(), &expected, &proof).unwrap());
    assert!(!suite
        .verify(&recipient.key(), &acceptance(b"wrong challenge"), &proof)
        .unwrap());

    // A replay of this link cannot create another registry revision.
    let recipient_link = suite
        .sign(
            &identity.key(),
            &identity.secret(),
            &registry.body(&recipient.key(), false),
        )
        .unwrap();
    assert!(registry.apply(&*suite, &recipient.key(), false, &recipient_link));
    assert!(!registry.apply(&*suite, &recipient.key(), false, &recipient_link));
    let offer_id = suite.generate_hash(&offer).to_string();
    let acceptance_id = suite.generate_hash(&expected).to_string();
    let admitted_head = registry.head.clone();
    let history = (
        identity.key(),
        vec![
            (publisher.key(), false, owner_link),
            (recipient.key(), false, recipient_link.clone()),
        ],
    );
    let admission = (&offer_id, &acceptance_id, &admitted_head);
    let admission_slot = b"exchange-invitation-admission";
    let stage = || async {
        let tx = sender.table.transact();
        tx.store_json(SNAPSHOT, REGISTRY_SLOT, &history)
            .await
            .unwrap();
        tx.store_json(SNAPSHOT, admission_slot, &admission)
            .await
            .unwrap();
        tx
    };
    stage().await.rollback();
    assert!(sender
        .table
        .load(SNAPSHOT, REGISTRY_SLOT)
        .await
        .unwrap()
        .is_none());
    assert!(sender
        .table
        .load(SNAPSHOT, admission_slot)
        .await
        .unwrap()
        .is_none());
    stage().await.commit().await.unwrap();
    drop(suite);
    drop(crypto);
    drop(sender_api);
    sender.shutdown().await;

    let mut sender = Engine::open(sender_config).await.unwrap();
    let sender_api = sender.api.clone();
    let crypto = sender_api.crypto().unwrap();
    let suite = crypto.get(CRYPTO_KIND_VLD0).unwrap();
    let saved: RegistryState = sender
        .table
        .load_json(SNAPSHOT, REGISTRY_SLOT)
        .await
        .unwrap()
        .unwrap();
    let mut registry = restore_registry(&*suite, &identity.key(), &saved).unwrap();
    let outcome: (String, String, String) = sender
        .table
        .load_json(SNAPSHOT, admission_slot)
        .await
        .unwrap()
        .unwrap();
    let prior_outcome = |offered: &str, accepted: &str| {
        (outcome.0 == offered && outcome.1 == accepted && outcome.2 == registry.head)
            .then_some(outcome.2.as_str())
    };
    assert_eq!(
        prior_outcome(&offer_id, &acceptance_id),
        Some(admitted_head.as_str())
    );
    assert_eq!(prior_outcome(&offer_id, "conflicting acceptance"), None);
    assert!(!registry.apply(&*suite, &recipient.key(), false, &recipient_link));
    let key = suite.random_shared_secret();
    let activation =
        RegistryActivation::issue(&*suite, &authority, &registry, &publisher, &key).unwrap();
    let dispatch = |registry: &DeviceRegistry, bytes: &[u8], mailbox: &mut Vec<Record>| {
        if activation.permits(&*suite, &authority, registry, &publisher.key(), &key)
            && activation.recipients.contains(&recipient.key())
        {
            mailbox.push(seal(&*suite, &authority, &publisher, &key, bytes).unwrap());
        }
    };
    let mut mailbox = Vec::new();
    dispatch(&registry, &snapshot, &mut mailbox);
    assert_eq!(mailbox.len(), 1);
    let receiver = Engine::open(receiver_config.clone()).await.unwrap();
    assert!(receiver.read().await.unwrap().is_none());
    let receiver_crypto = receiver.api.crypto().unwrap();
    let receiver_suite = receiver_crypto.get(CRYPTO_KIND_VLD0).unwrap();
    let mut context = Vec::new();
    ciborium::into_writer(
        &(
            "fixture.exchange.wrap",
            authority.scope,
            authority.head,
            &activation.proof,
            publisher.key(),
            recipient.key(),
            sender_dh.key(),
            receiver_dh.key(),
        ),
        &mut context,
    )
    .unwrap();
    let wrapping = suite
        .generate_shared_secret(&receiver_dh.key(), &sender_dh.secret(), &context)
        .unwrap();
    let nonce = suite.random_nonce();
    let wrapped = suite
        .encrypt_aead(key.ref_value().as_ref(), &nonce, &wrapping, Some(&context))
        .unwrap();
    let mut envelope = Vec::new();
    ciborium::into_writer(&(&context, &nonce, &wrapped), &mut envelope).unwrap();
    let proof = suite
        .sign(&publisher.key(), &publisher.secret(), &envelope)
        .unwrap();
    let wire = encode_envelope(&nonce, &wrapped, &proof);
    assert!(decode_envelope(&wire[..wire.len() - 1]).is_none());
    let mut trailing = wire.clone();
    trailing.push(0);
    assert!(decode_envelope(&trailing).is_none());
    let mut unknown_version = wire.clone();
    unknown_version[1] = 2;
    assert!(decode_envelope(&unknown_version).is_none());
    let mut tampered = wire.clone();
    tampered[30] ^= 1;
    let (nonce, altered, proof) = decode_envelope(&tampered).unwrap();
    let mut altered_transcript = Vec::new();
    ciborium::into_writer(&(&context, &nonce, altered), &mut altered_transcript).unwrap();
    assert!(!receiver_suite
        .verify(&authority.admin, &altered_transcript, &proof)
        .unwrap());
    let (nonce, wrapped, proof) = decode_envelope(&wire).unwrap();
    let mut envelope = Vec::new();
    ciborium::into_writer(&(&context, &nonce, wrapped), &mut envelope).unwrap();
    assert!(receiver_suite
        .verify(&authority.admin, &envelope, &proof)
        .unwrap());
    let wrong = receiver_suite
        .generate_shared_secret(
            &sender_dh.key(),
            &receiver_suite.generate_keypair().secret(),
            &context,
        )
        .unwrap();
    assert!(receiver_suite
        .decrypt_aead(wrapped, &nonce, &wrong, Some(&context))
        .is_err());
    let unwrapping = receiver_suite
        .generate_shared_secret(&sender_dh.key(), &receiver_dh.secret(), &context)
        .unwrap();
    let raw = zeroize::Zeroizing::new(
        receiver_suite
            .decrypt_aead(wrapped, &nonce, &unwrapping, Some(&context))
            .unwrap(),
    );
    assert_eq!(raw.len(), 32);
    let received_key = SharedSecret::new(CRYPTO_KIND_VLD0, BareSharedSecret::new(raw.as_slice()));
    assert!(activation.permits(
        &*receiver_suite,
        &authority,
        &registry,
        &publisher.key(),
        &received_key
    ));
    let record = queued_record(&sender, mailbox.pop().unwrap()).await;
    let delivery_id = suite
        .generate_hash(&manifest(&authority, &record.0))
        .to_string();
    let expected_digest = suite.generate_hash(&snapshot).to_string();
    let imported = open(&*receiver_suite, &authority, &received_key, &record).unwrap();
    let doc = Document::restore(&imported).unwrap();
    assert_eq!(doc.contents(), "offline 🌲");
    // First delivery to an empty fixture replica. Record the exact snapshot
    // and its digest together, then verify both after reopen before ACK.
    let digest = receiver_suite.generate_hash(&imported).to_string();
    let tx = receiver.table.transact();
    tx.store(SNAPSHOT, NOTE, &imported).await.unwrap();
    tx.store_json(SNAPSHOT, b"exchange-receipt", &(&delivery_id, &digest))
        .await
        .unwrap();
    tx.commit().await.unwrap();
    drop(receiver_suite);
    drop(receiver_crypto);
    receiver.shutdown().await;
    let receiver = Engine::open(receiver_config).await.unwrap();
    let saved = receiver.load_snapshot().await.unwrap().unwrap();
    let (saved_delivery, receipt): (String, String) = receiver
        .table
        .load_json(SNAPSHOT, b"exchange-receipt")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(suite.generate_hash(&saved).to_string(), receipt);
    let acknowledgement = |delivery: &str, digest: &str| {
        let mut bytes = Vec::new();
        ciborium::into_writer(
            &(
                "fixture.exchange.persisted",
                authority.scope,
                authority.head,
                &activation.proof,
                publisher.key(),
                recipient.key(),
                delivery,
                digest,
            ),
            &mut bytes,
        )
        .unwrap();
        bytes
    };
    let confirmed = acknowledgement(&saved_delivery, &receipt);
    let receiver_crypto = receiver.api.crypto().unwrap();
    let receiver_suite = receiver_crypto.get(CRYPTO_KIND_VLD0).unwrap();
    let ack = receiver_suite
        .sign(&recipient.key(), &recipient.secret(), &confirmed)
        .unwrap();
    drop(receiver_suite);
    drop(receiver_crypto);
    let expected = acknowledgement(&delivery_id, &expected_digest);
    assert!(suite.verify(&recipient.key(), &expected, &ack).unwrap());
    assert!(!suite.verify(&publisher.key(), &expected, &ack).unwrap());
    assert!(!suite
        .verify(
            &recipient.key(),
            &acknowledgement("other delivery", &expected_digest),
            &ack
        )
        .unwrap());
    assert_eq!(
        receiver.read().await.unwrap().as_deref(),
        Some("offline 🌲")
    );
    sender.edit("pending after removal").await.unwrap();
    let body = registry.body(&publisher.key(), true);
    let proof = suite
        .sign(&identity.key(), &identity.secret(), &body)
        .unwrap();
    assert!(registry.apply(&*suite, &publisher.key(), true, &proof));
    dispatch(
        &registry,
        &sender.load_snapshot().await.unwrap().unwrap(),
        &mut mailbox,
    );
    assert!(mailbox.is_empty());
    assert_eq!(
        sender.recover_pending_revision(2).await.unwrap().as_deref(),
        Some("pending after removal")
    );
    receiver.shutdown().await;
    drop(suite);
    drop(crypto);
    sender.table.delete(SNAPSHOT, admission_slot).await.unwrap();
    sender.table.delete(SNAPSHOT, REGISTRY_SLOT).await.unwrap();
    sender.shutdown().await;
}

// Test-only, detached node. Re-read only bytes we wrote ourselves. This is
// deliberately not a network parser or evidence of remote publication.
async fn queued_record(engine: &Engine, record: Record) -> Record {
    use veilid_core::{DHTReportScope, DHTSchema};
    let mut bytes = Vec::new();
    ciborium::into_writer(&record, &mut bytes).unwrap();
    assert!(bytes.len() <= 32768);
    drop(record);
    let routing = engine.api.routing_context().unwrap();
    let descriptor = routing
        .create_dht_record(CRYPTO_KIND_VLD0, DHTSchema::dflt(1).unwrap(), None)
        .await
        .unwrap();
    let key = descriptor.key();
    assert!(routing
        .set_dht_value(key.clone(), 0, bytes.clone(), None)
        .await
        .unwrap()
        .is_none());
    routing.close_dht_record(key.clone()).await.unwrap();
    let reopened = routing.open_dht_record(key.clone(), None).await.unwrap();
    assert!(reopened.key() == key);
    let report = routing
        .inspect_dht_record(key.clone(), None, DHTReportScope::Local)
        .await
        .unwrap();
    assert!(report.offline_subkeys().data().contains(0));
    let value = routing
        .get_dht_value(key.clone(), 0, false)
        .await
        .unwrap()
        .unwrap();
    assert!(value.data() == bytes);
    let restored = ciborium::from_reader(value.data()).unwrap();
    routing.close_dht_record(key.clone()).await.unwrap();
    routing.delete_dht_record(key).await.unwrap();
    restored
}
