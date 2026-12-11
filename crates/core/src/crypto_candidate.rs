//! Local G1/G2 cryptographic experiments, not a registered wire protocol.
use super::*;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen_test::wasm_bindgen_test;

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
    let engine = {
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
    let engine = Engine::start(None).await.unwrap();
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
        // Synthetic payload only: no production epoch serialization or distribution.
        let payload = b"synthetic epoch package";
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
    engine.shutdown().await;
}
