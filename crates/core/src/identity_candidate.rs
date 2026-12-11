//! Local synthetic identity lifecycle candidate; no production API or wire format.
use super::*;
use crate::recovery_vectors::{derive, recover_phrase, ROOT};
use veilid_core::{BarePublicKey, BareSecretKey, PublicKey, SecretKey, Signature};
use zeroize::Zeroizing;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen_test::wasm_bindgen_test;

const SLOT: &str = "fixture_identity_device_v1";

fn root_keys(phrase: &str) -> Option<(PublicKey, SecretKey)> {
    let entropy = recover_phrase(phrase)?;
    let seed = derive(&entropy, ROOT);
    let signing = ed25519_dalek::SigningKey::from_bytes(&seed);
    Some((
        PublicKey::new(
            CRYPTO_KIND_VLD0,
            BarePublicKey::new(&signing.verifying_key().to_bytes()),
        ),
        SecretKey::new(CRYPTO_KIND_VLD0, BareSecretKey::new(&seed[..])),
    ))
}

fn transcript(root: &PublicKey, device: &PublicKey, domain: &str) -> Vec<u8> {
    let mut bytes = Vec::new();
    ciborium::into_writer(
        &(domain, 1u64, "VLD0", root.to_string(), device.to_string()),
        &mut bytes,
    )
    .expect("fixture transcript");
    bytes
}

struct Credential {
    root: PublicKey,
    device: PublicKey,
    authorization: Signature,
    possession: Signature,
}

impl Credential {
    fn authorization_bytes(&self) -> Vec<u8> {
        transcript(
            &self.root,
            &self.device,
            "veispace.fixture.identity.authorize",
        )
    }

    fn possession_bytes(&self) -> Vec<u8> {
        transcript(
            &self.root,
            &self.device,
            "veispace.fixture.identity.possession",
        )
    }
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test)]
#[cfg_attr(not(target_arch = "wasm32"), tokio::test)]
async fn recovered_identity_authorizes_independent_device() {
    #[cfg(not(target_arch = "wasm32"))]
    let dir = tempfile::tempdir().unwrap();
    #[cfg(not(target_arch = "wasm32"))]
    let engine = {
        let mut config = VeilidConfig::new(
            "VeiSpaceIdentityFixture",
            "VeiSpace",
            "org",
            dir.path().to_str(),
            None,
        );
        config.protected_store.always_use_insecure_storage = true;
        Engine::open(config).await.unwrap()
    };
    #[cfg(target_arch = "wasm32")]
    let engine = Engine::start(None).await.unwrap();
    {
        let crypto = engine.api.crypto().unwrap();
        let suite = crypto.get(CRYPTO_KIND_VLD0).unwrap();
        let phrase = Zeroizing::new(format!("{}art", "abandon ".repeat(23)));
        let (root, secret) = root_keys(&phrase).expect("synthetic root");
        let (recovered, recovered_secret) = root_keys(&phrase).expect("synthetic recovery");
        assert!(root == recovered);
        let different_entropy = Zeroizing::new([1u8; 32]);
        let different_phrase = Zeroizing::new(
            bip39::Mnemonic::from_entropy_in(bip39::Language::English, &different_entropy[..])
                .unwrap()
                .to_string(),
        );
        assert!(root != root_keys(&different_phrase).unwrap().0);
        assert!(suite.validate_keypair(&root, &secret).unwrap());
        assert!(suite
            .validate_keypair(&recovered, &recovered_secret)
            .unwrap());
        let device = suite.generate_keypair();
        let other = suite.generate_keypair();
        assert!(root != device.key());
        assert!(device.key() != other.key());
        let auth = transcript(&root, &device.key(), "veispace.fixture.identity.authorize");
        let possession = transcript(&root, &device.key(), "veispace.fixture.identity.possession");
        let credential = Credential {
            root: root.clone(),
            device: device.key(),
            authorization: suite.sign(&root, &secret, &auth).unwrap(),
            possession: suite
                .sign(&device.key(), &device.secret(), &possession)
                .unwrap(),
        };
        drop(secret);
        drop(recovered_secret);
        assert!(suite
            .verify(
                &recovered,
                &credential.authorization_bytes(),
                &credential.authorization
            )
            .unwrap());
        assert!(suite
            .verify(
                &credential.device,
                &credential.possession_bytes(),
                &credential.possession
            )
            .unwrap());
        assert!(!suite
            .verify(
                &other.key(),
                &credential.authorization_bytes(),
                &credential.authorization
            )
            .unwrap());
        assert!(!suite
            .verify(
                &credential.root,
                &credential.possession_bytes(),
                &credential.authorization
            )
            .unwrap());
        let substituted = transcript(
            &credential.root,
            &other.key(),
            "veispace.fixture.identity.authorize",
        );
        assert!(!suite
            .verify(&credential.root, &substituted, &credential.authorization)
            .unwrap());
        assert!(root_keys("invalid").is_none());
        // Persist only the independently generated device secret, never the root.
        // Browser storage and native insecure fixture storage are not secure keychains.
        let store = engine.api.protected_store().unwrap();
        assert!(store.load_user_secret(SLOT).unwrap().is_none());
        let device_secret = device.secret();
        store
            .save_user_secret(SLOT, device_secret.ref_value().as_ref())
            .unwrap();
        let stored = Zeroizing::new(store.load_user_secret(SLOT).unwrap().expect("device slot"));
        assert!(stored.len() == 32);
        let restored = SecretKey::new(CRYPTO_KIND_VLD0, BareSecretKey::new(stored.as_slice()));
        assert!(suite
            .validate_keypair(&credential.device, &restored)
            .unwrap());
        assert!(!suite.validate_keypair(&other.key(), &restored).unwrap());
        assert!(store.remove_user_secret(SLOT).unwrap());
        assert!(store.load_user_secret(SLOT).unwrap().is_none());
    }
    engine.shutdown().await;
}

// Model the two-store bootstrap boundary. A secret-only interrupted write is
// blocked, not automatically deleted or treated as an activated identity.
#[derive(Debug, PartialEq, Eq)]
enum BootstrapState {
    Empty,
    Interrupted,
    Invalid,
    Ready,
}

fn bootstrap_state(
    secret_present: bool,
    credential_present: bool,
    verified: bool,
) -> BootstrapState {
    match (secret_present, credential_present, verified) {
        (false, false, _) => BootstrapState::Empty,
        (true, false, _) => BootstrapState::Interrupted,
        (true, true, true) => BootstrapState::Ready,
        _ => BootstrapState::Invalid,
    }
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test)]
#[cfg_attr(not(target_arch = "wasm32"), test)]
fn interrupted_bootstrap_fails_closed() {
    use BootstrapState::*;
    assert_eq!(bootstrap_state(false, false, false), Empty);
    assert_eq!(bootstrap_state(true, false, false), Interrupted);
    assert_eq!(bootstrap_state(false, true, true), Invalid);
    assert_eq!(bootstrap_state(true, true, false), Invalid);
    assert_eq!(bootstrap_state(true, true, true), Ready);
}

// Separate fixture namespace; no production identity records are read or written.
const PUBLIC_SLOT: &[u8] = b"fixture-identity-public-v1";
type PublicRecord = (PublicKey, PublicKey, Signature, Signature);

async fn inspect_bootstrap(engine: &Engine) -> BootstrapState {
    let store = engine.api.protected_store().unwrap();
    let secret = store.load_user_secret(SLOT).unwrap().map(Zeroizing::new);
    let record = engine
        .table
        .load_json::<PublicRecord>(SNAPSHOT, PUBLIC_SLOT)
        .await;
    let Ok(record) = record else {
        return BootstrapState::Invalid;
    };
    let verified = match (&secret, &record) {
        (Some(secret), Some((root, device, auth, possession))) if secret.len() == 32 => {
            let crypto = engine.api.crypto().unwrap();
            let suite = crypto.get(CRYPTO_KIND_VLD0).unwrap();
            let key = SecretKey::new(CRYPTO_KIND_VLD0, BareSecretKey::new(secret.as_slice()));
            root.kind() == CRYPTO_KIND_VLD0
                && device.kind() == CRYPTO_KIND_VLD0
                && root != device
                && suite.validate_keypair(device, &key).unwrap_or(false)
                && suite
                    .verify(
                        root,
                        &transcript(root, device, "veispace.fixture.identity.authorize"),
                        auth,
                    )
                    .unwrap_or(false)
                && suite
                    .verify(
                        device,
                        &transcript(root, device, "veispace.fixture.identity.possession"),
                        possession,
                    )
                    .unwrap_or(false)
        }
        _ => false,
    };
    bootstrap_state(secret.is_some(), record.is_some(), verified)
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test)]
#[cfg_attr(not(target_arch = "wasm32"), tokio::test)]
async fn persisted_bootstrap_reopens_and_rejects_mismatch() {
    #[cfg(not(target_arch = "wasm32"))]
    let dir = tempfile::tempdir().unwrap();
    #[cfg(not(target_arch = "wasm32"))]
    let mut config = VeilidConfig::new(
        "VeiSpaceIdentityRestart",
        "VeiSpace",
        "org",
        dir.path().to_str(),
        None,
    );
    #[cfg(target_arch = "wasm32")]
    let mut config = VeilidConfig {
        program_name: "VeiSpaceIdentityRestart".into(),
        ..VeilidConfig::default()
    };
    config.namespace = "veispace_identity_restart_fixture".into();
    #[cfg(not(target_arch = "wasm32"))]
    {
        config.protected_store.always_use_insecure_storage = true;
    }
    let engine = Engine::open(config.clone()).await.unwrap();
    assert_eq!(inspect_bootstrap(&engine).await, BootstrapState::Empty);
    let record = {
        let crypto = engine.api.crypto().unwrap();
        let suite = crypto.get(CRYPTO_KIND_VLD0).unwrap();
        let root = suite.generate_keypair();
        let device = suite.generate_keypair();
        let auth = suite
            .sign(
                &root.key(),
                &root.secret(),
                &transcript(
                    &root.key(),
                    &device.key(),
                    "veispace.fixture.identity.authorize",
                ),
            )
            .unwrap();
        let proof = suite
            .sign(
                &device.key(),
                &device.secret(),
                &transcript(
                    &root.key(),
                    &device.key(),
                    "veispace.fixture.identity.possession",
                ),
            )
            .unwrap();
        engine
            .api
            .protected_store()
            .unwrap()
            .save_user_secret(SLOT, device.secret().ref_value().as_ref())
            .unwrap();
        (root.key(), device.key(), auth, proof)
    };
    engine.shutdown().await;
    let engine = Engine::open(config.clone()).await.unwrap();
    assert_eq!(
        inspect_bootstrap(&engine).await,
        BootstrapState::Interrupted
    );
    engine
        .table
        .store_json(SNAPSHOT, PUBLIC_SLOT, &record)
        .await
        .unwrap();
    engine.shutdown().await;
    let engine = Engine::open(config).await.unwrap();
    assert_eq!(inspect_bootstrap(&engine).await, BootstrapState::Ready);
    let mut bad = record;
    bad.3 = bad.2.clone();
    engine
        .table
        .store_json(SNAPSHOT, PUBLIC_SLOT, &bad)
        .await
        .unwrap();
    assert_eq!(inspect_bootstrap(&engine).await, BootstrapState::Invalid);
    assert!(engine
        .api
        .protected_store()
        .unwrap()
        .remove_user_secret(SLOT)
        .unwrap());
    assert_eq!(inspect_bootstrap(&engine).await, BootstrapState::Invalid);
    engine.table.delete(SNAPSHOT, PUBLIC_SLOT).await.unwrap();
    assert_eq!(inspect_bootstrap(&engine).await, BootstrapState::Empty);
    engine.shutdown().await;
}

// Candidate semantic registry. Authentication is a separate prerequisite;
// this model does not accept network input or claim signed-chain finality.
struct Registry {
    admin: u8,
    active: Vec<u8>,
    seen: Vec<u8>,
    sequence: u64,
}

impl Registry {
    fn new(admin: u8) -> Self {
        Self {
            admin,
            active: vec![admin],
            seen: vec![admin],
            sequence: 0,
        }
    }

    fn apply(&mut self, issuer: u8, sequence: u64, op: RegistryOp) -> bool {
        if issuer != self.admin || self.sequence.checked_add(1) != Some(sequence) {
            return false;
        }
        match op {
            RegistryOp::Link(device) if !self.seen.contains(&device) && self.seen.len() < 32 => {
                self.active.push(device);
                self.seen.push(device);
            }
            RegistryOp::Revoke(device) if device != self.admin && self.active.contains(&device) => {
                self.active.retain(|id| *id != device);
            }
            RegistryOp::Transfer(device)
                if device != self.admin && self.active.contains(&device) =>
            {
                self.admin = device;
            }
            _ => return false,
        }
        self.sequence = sequence;
        true
    }
}

enum RegistryOp {
    Link(u8),
    Revoke(u8),
    Transfer(u8),
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test)]
#[cfg_attr(not(target_arch = "wasm32"), test)]
fn registry_single_admin_targeted_revocation_and_transfer() {
    use RegistryOp::*;
    let mut registry = Registry::new(1);
    assert!(registry.apply(1, 1, Link(2)));
    assert!(!registry.apply(2, 2, Link(3)));
    assert!(registry.apply(1, 2, Link(3)));
    assert!(!registry.apply(1, 3, Revoke(1)));
    assert!(registry.apply(1, 3, Revoke(2)));
    assert!(registry.active.contains(&3));
    assert!(!registry.apply(1, 4, Link(2)));
    assert!(!registry.apply(1, 4, Transfer(2)));
    assert!(registry.apply(1, 4, Transfer(3)));
    assert!(!registry.apply(1, 5, Link(4)));
    assert!(!registry.apply(3, 6, Link(4)));
    assert!(registry.apply(3, 5, Link(4)));
    assert!(!registry.apply(3, 5, Revoke(1)));
}
