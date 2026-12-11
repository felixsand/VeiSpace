//! Candidate G1 transcript for an identity-registry device revocation.
//! These fields and bytes are exercised only by fixture tests.

use super::*;
use ciborium::value::Value;

#[derive(Clone, Copy)]
struct Revocation<'a> {
    domain: &'a str,
    version: u64,
    suite: &'a str,
    identity: [u8; 32],
    generation: u64,
    sequence: u64,
    predecessor: [u8; 32],
    issuer: [u8; 32],
    operation: u64,
    device: [u8; 32],
}

const FIXTURE: Revocation<'static> = Revocation {
    domain: "veispace.identity.revision",
    version: 1,
    suite: "VLD0",
    identity: [0x11; 32],
    generation: 1,
    sequence: 24,
    predecessor: [0x22; 32],
    issuer: [0x33; 32],
    operation: 1,
    device: [0x44; 32],
};

impl Revocation<'_> {
    fn encode(self) -> Vec<u8> {
        let fields = Value::Array(vec![
            Value::Text(self.domain.into()),
            self.version.into(),
            Value::Text(self.suite.into()),
            Value::Bytes(self.identity.into()),
            self.generation.into(),
            self.sequence.into(),
            Value::Bytes(self.predecessor.into()),
            Value::Bytes(self.issuer.into()),
            self.operation.into(),
            Value::Bytes(self.device.into()),
        ]);
        let mut bytes = Vec::new();
        ciborium::into_writer(&fields, &mut bytes).unwrap();
        bytes
    }
}

fn is_canonical_fixture_transcript(bytes: &[u8]) -> bool {
    if bytes.len() > 200 {
        return false;
    }
    let Ok(Value::Array(fields)) = ciborium::de::from_reader_with_recursion_limit(bytes, 2) else {
        return false;
    };
    let [domain, version, suite, identity, generation, sequence, predecessor, issuer, operation, device] =
        fields.as_slice()
    else {
        return false;
    };
    if domain.as_text() != Some(FIXTURE.domain)
        || version.as_integer().and_then(|n| u64::try_from(n).ok()) != Some(FIXTURE.version)
        || suite.as_text() != Some(FIXTURE.suite)
        || operation.as_integer().and_then(|n| u64::try_from(n).ok()) != Some(FIXTURE.operation)
        || [generation, sequence].iter().any(|field| {
            field
                .as_integer()
                .and_then(|n| u64::try_from(n).ok())
                .is_none()
        })
        || [identity, predecessor, issuer, device]
            .iter()
            .any(|field| field.as_bytes().is_none_or(|value| value.len() != 32))
    {
        return false;
    }
    let mut canonical = Vec::new();
    ciborium::into_writer(&Value::Array(fields), &mut canonical).is_ok() && canonical == bytes
}

#[test]
fn candidate_revocation_has_exact_cbor_bytes() {
    // Independent byte construction using CBOR major types and shortest lengths.
    let mut expected = vec![0x8a, 0x78, 26];
    expected.extend_from_slice(b"veispace.identity.revision");
    expected.extend_from_slice(b"\x01\x64VLD0\x58\x20");
    expected.extend_from_slice(&[0x11; 32]);
    expected.extend_from_slice(b"\x01\x18\x18\x58\x20");
    expected.extend_from_slice(&[0x22; 32]);
    expected.extend_from_slice(b"\x58\x20");
    expected.extend_from_slice(&[0x33; 32]);
    expected.extend_from_slice(b"\x01\x58\x20");
    expected.extend_from_slice(&[0x44; 32]);
    assert_eq!(FIXTURE.encode(), expected);
    assert!(is_canonical_fixture_transcript(&expected));
    assert!(!is_canonical_fixture_transcript(
        &expected[..expected.len() - 1]
    ));
    expected.push(0);
    assert!(!is_canonical_fixture_transcript(&expected));
}

#[tokio::test]
async fn veilid_signature_binds_candidate_revocation_fields() {
    let root = tempfile::tempdir().unwrap();
    let mut config = VeilidConfig::new(
        "VeiSpaceTranscript",
        "VeiSpace",
        "org",
        root.path().to_str(),
        None,
    );
    config.protected_store.always_use_insecure_storage = true;
    let engine = Engine::open(config).await.unwrap();
    {
        let crypto = engine.api.crypto().unwrap();
        let suite = crypto.get(CRYPTO_KIND_VLD0).unwrap();
        let key = suite.generate_keypair();
        let original = FIXTURE.encode();
        let signature = suite.sign(&key.key(), &key.secret(), &original).unwrap();
        assert!(suite.verify(&key.key(), &original, &signature).unwrap());
        for (field, altered) in [
            (
                "domain",
                Revocation {
                    domain: "veispace.space.revision",
                    ..FIXTURE
                },
            ),
            (
                "version",
                Revocation {
                    version: 2,
                    ..FIXTURE
                },
            ),
            (
                "suite",
                Revocation {
                    suite: "OTHER",
                    ..FIXTURE
                },
            ),
            (
                "identity",
                Revocation {
                    identity: [1; 32],
                    ..FIXTURE
                },
            ),
            (
                "generation",
                Revocation {
                    generation: 2,
                    ..FIXTURE
                },
            ),
            (
                "sequence",
                Revocation {
                    sequence: 25,
                    ..FIXTURE
                },
            ),
            (
                "predecessor",
                Revocation {
                    predecessor: [2; 32],
                    ..FIXTURE
                },
            ),
            (
                "issuer",
                Revocation {
                    issuer: [3; 32],
                    ..FIXTURE
                },
            ),
            (
                "operation",
                Revocation {
                    operation: 2,
                    ..FIXTURE
                },
            ),
            (
                "device",
                Revocation {
                    device: [4; 32],
                    ..FIXTURE
                },
            ),
        ] {
            assert!(
                !suite
                    .verify(&key.key(), &altered.encode(), &signature)
                    .unwrap(),
                "{field}"
            );
        }
        let other_key = suite.generate_keypair();
        assert!(!suite
            .verify(&other_key.key(), &original, &signature)
            .unwrap());

        let mut noncanonical = original.clone();
        let version_index = 3 + FIXTURE.domain.len();
        noncanonical.splice(version_index..=version_index, [0x18, 0x01]);
        assert!(!suite.verify(&key.key(), &noncanonical, &signature).unwrap());
        let alternate_signature = suite
            .sign(&key.key(), &key.secret(), &noncanonical)
            .unwrap();
        assert!(suite
            .verify(&key.key(), &noncanonical, &alternate_signature)
            .unwrap());
        assert!(!is_canonical_fixture_transcript(&noncanonical));
    }
    engine.shutdown().await;
}
