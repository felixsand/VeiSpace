//! Local G1/G2 cryptographic experiments, not a registered wire protocol.
use super::*;
use crate::authority_window::{Admission, AuthorityWindow};
use veilid_core::{BareSharedSecret, SharedSecret};
#[cfg(target_arch = "wasm32")]
use wasm_bindgen_test::wasm_bindgen_test;
use zeroize::Zeroizing;

fn context(domain: &str, scope: u8, epoch: u64, binding: &str) -> Vec<u8> {
    let mut bytes = Vec::new();
    ciborium::into_writer(&(domain, 1u64, "VLD0", scope, epoch, binding), &mut bytes)
        .expect("fixture encoding");
    bytes
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test)]
#[cfg_attr(not(target_arch = "wasm32"), tokio::test)]
async fn signed_transfer_and_encrypted_epoch_candidates() {
    #[cfg(not(target_arch = "wasm32"))]
    let dir = tempfile::tempdir().unwrap();
    #[cfg(not(target_arch = "wasm32"))]
    let mut engine = {
        let mut config = VeilidConfig::new(
            "VeiSpaceCryptoFixture",
            "VeiSpace",
            "org",
            dir.path().to_str(),
            None,
        );
        config.protected_store.always_use_insecure_storage = true;
        Engine::open(config).await.unwrap()
    };
    #[cfg(target_arch = "wasm32")]
    let mut engine = Engine::start(None).await.unwrap();
    engine.create().await.unwrap();
    engine.edit("synthetic pending content").await.unwrap();
    let pending = engine.recover_pending_revision(1).await.unwrap().unwrap();
    assert_eq!(pending, "synthetic pending content");
    {
        let crypto = engine.api.crypto().unwrap();
        let suite = crypto.get(CRYPTO_KIND_VLD0).unwrap();
        let admin = suite.generate_keypair();
        let successor = suite.generate_keypair();
        let outsider = suite.generate_keypair();
        let binding = format!("{}:{}:genesis", admin.key(), successor.key());
        let transfer = context("fixture.space.transfer", 1, 1, &binding);
        let acceptance = context("fixture.space.accept", 1, 1, &binding);
        let signature = suite
            .sign(&admin.key(), &admin.secret(), &transfer)
            .unwrap();
        let proof = suite
            .sign(&successor.key(), &successor.secret(), &acceptance)
            .unwrap();
        assert!(suite.verify(&admin.key(), &transfer, &signature).unwrap());
        assert!(suite.verify(&successor.key(), &acceptance, &proof).unwrap());
        assert!(!suite.verify(&outsider.key(), &acceptance, &proof).unwrap());
        assert!(!suite.verify(&admin.key(), &acceptance, &signature).unwrap());
        let wrong_scope = context("fixture.space.transfer", 2, 1, &binding);
        assert!(!suite
            .verify(&admin.key(), &wrong_scope, &signature)
            .unwrap());
        let wrong_sequence = context("fixture.space.transfer", 1, 2, &binding);
        assert!(!suite
            .verify(&admin.key(), &wrong_sequence, &signature)
            .unwrap());

        let epoch = suite.random_shared_secret();
        let rotated = suite.random_shared_secret();
        let nonce = suite.random_nonce();
        let aad = context("fixture.space.object", 1, 1, "object-1");
        let plaintext = b"synthetic local content";
        let ciphertext = suite
            .encrypt_aead(plaintext, &nonce, &epoch, Some(&aad))
            .unwrap();
        assert_eq!(
            suite
                .decrypt_aead(&ciphertext, &nonce, &epoch, Some(&aad))
                .unwrap(),
            plaintext
        );
        assert!(suite
            .decrypt_aead(&ciphertext, &nonce, &rotated, Some(&aad))
            .is_err());
        let wrong_epoch = context("fixture.space.object", 1, 2, "object-1");
        assert!(suite
            .decrypt_aead(&ciphertext, &nonce, &epoch, Some(&wrong_epoch))
            .is_err());
        let mut tampered = ciphertext.clone();
        tampered[0] ^= 1;
        assert!(suite
            .decrypt_aead(&tampered, &nonce, &epoch, Some(&aad))
            .is_err());

        // Separate ephemeral envelope keys, not device signing keys.
        let sender = suite.generate_keypair();
        let recipient = suite.generate_keypair();
        let other = suite.generate_keypair();
        let binding = format!("{}:{}", sender.key(), recipient.key());
        let envelope_context = context("fixture.space.envelope", 1, 2, &binding);
        let wrapping = suite
            .generate_shared_secret(&recipient.key(), &sender.secret(), &envelope_context)
            .unwrap();
        let unwrapping = suite
            .generate_shared_secret(&sender.key(), &recipient.secret(), &envelope_context)
            .unwrap();
        let unauthorized = suite
            .generate_shared_secret(&sender.key(), &other.secret(), &envelope_context)
            .unwrap();
        let envelope_nonce = suite.random_nonce();
        let epoch_bytes = rotated.ref_value();
        let payload = epoch_bytes.as_ref();
        let envelope = suite
            .encrypt_aead(payload, &envelope_nonce, &wrapping, Some(&envelope_context))
            .unwrap();
        assert_eq!(
            suite
                .decrypt_aead(
                    &envelope,
                    &envelope_nonce,
                    &unwrapping,
                    Some(&envelope_context)
                )
                .unwrap(),
            payload
        );
        assert!(suite
            .decrypt_aead(
                &envelope,
                &envelope_nonce,
                &unauthorized,
                Some(&envelope_context)
            )
            .is_err());
        // Authenticate the envelope issuer and exact ciphertext before opening.
        let mut envelope_body = envelope_context.clone();
        ciborium::into_writer(&(envelope_nonce.to_string(), &envelope), &mut envelope_body)
            .unwrap();
        let issuer_proof = suite
            .sign(&successor.key(), &successor.secret(), &envelope_body)
            .unwrap();
        assert!(suite
            .verify(&successor.key(), &envelope_body, &issuer_proof)
            .unwrap());
        assert!(!suite
            .verify(&admin.key(), &envelope_body, &issuer_proof)
            .unwrap());
        let opened = Zeroizing::new(
            suite
                .decrypt_aead(
                    &envelope,
                    &envelope_nonce,
                    &unwrapping,
                    Some(&envelope_context),
                )
                .unwrap(),
        );
        assert_eq!(opened.len(), 32);
        let recovered_epoch =
            SharedSecret::new(CRYPTO_KIND_VLD0, BareSharedSecret::new(opened.as_slice()));

        // Local bounded object: one chunk, signed ciphertext manifest, no network.
        assert!(pending.len() <= 1024);
        let object_nonce = suite.random_nonce();
        let object_aad = context("fixture.space.chunk", 1, 2, "object-2:0:1");
        let chunk = suite
            .encrypt_aead(
                pending.as_bytes(),
                &object_nonce,
                &recovered_epoch,
                Some(&object_aad),
            )
            .unwrap();
        let chunk_hash = suite.generate_hash(&chunk);
        let mut manifest = context("fixture.space.manifest", 1, 2, "object-2");
        ciborium::into_writer(
            &(
                pending.len(),
                chunk.len(),
                object_nonce.to_string(),
                chunk_hash.to_string(),
            ),
            &mut manifest,
        )
        .unwrap();
        let manifest_proof = suite
            .sign(&successor.key(), &successor.secret(), &manifest)
            .unwrap();
        assert!(suite
            .verify(&successor.key(), &manifest, &manifest_proof)
            .unwrap());
        assert!(!suite
            .verify(&admin.key(), &manifest, &manifest_proof)
            .unwrap());
        assert_eq!(
            suite
                .decrypt_aead(&chunk, &object_nonce, &rotated, Some(&object_aad))
                .unwrap(),
            pending.as_bytes()
        );
        assert!(suite
            .decrypt_aead(&chunk, &object_nonce, &epoch, Some(&object_aad))
            .is_err());
        let mut corrupt_chunk = chunk.clone();
        corrupt_chunk[0] ^= 1;
        assert_ne!(suite.generate_hash(&corrupt_chunk), chunk_hash);
        manifest.push(0);
        assert!(!suite
            .verify(&successor.key(), &manifest, &manifest_proof)
            .unwrap());

        // Admit only authenticated fixture successors; competing signed evidence quarantines.
        let genesis = suite.generate_hash(b"fixture genesis");
        let parent: [u8; 32] = genesis.ref_value().as_ref().try_into().unwrap();
        let first: [u8; 32] = suite
            .generate_hash(&transfer)
            .ref_value()
            .as_ref()
            .try_into()
            .unwrap();
        let mut window = AuthorityWindow::new(parent, 0, 4);
        assert_eq!(window.admit(first, parent, 1), Ok(Admission::Accepted));
        assert!(window.admit(first, parent, 1).is_err());
        let competing = context(
            "fixture.space.transfer",
            1,
            1,
            &format!("{}:{}:genesis", admin.key(), outsider.key()),
        );
        let competing_proof = suite
            .sign(&admin.key(), &admin.secret(), &competing)
            .unwrap();
        assert!(suite
            .verify(&admin.key(), &competing, &competing_proof)
            .unwrap());
        let competing_acceptance = context(
            "fixture.space.accept",
            1,
            1,
            &format!("{}:{}:genesis", admin.key(), outsider.key()),
        );
        let competing_acceptance_proof = suite
            .sign(&outsider.key(), &outsider.secret(), &competing_acceptance)
            .unwrap();
        assert!(suite
            .verify(
                &outsider.key(),
                &competing_acceptance,
                &competing_acceptance_proof
            )
            .unwrap());
        let second = suite
            .generate_hash(&competing)
            .ref_value()
            .as_ref()
            .try_into()
            .unwrap();
        assert_eq!(window.admit(second, parent, 1), Ok(Admission::Fork));
        let wrong_context = context("fixture.space.envelope", 2, 2, &binding);
        assert!(suite
            .decrypt_aead(
                &envelope,
                &envelope_nonce,
                &unwrapping,
                Some(&wrong_context)
            )
            .is_err());
    }
    assert_eq!(engine.pending_revision_count().await.unwrap(), 2);

    assert_eq!(
        engine.recover_pending_revision(0).await.unwrap().as_deref(),
        Some("")
    );

    assert_eq!(
        engine.recover_pending_revision(1).await.unwrap().as_deref(),
        Some(pending.as_str())
    );

    engine.shutdown().await;
}
