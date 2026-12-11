//! Controlled C62 authority window. The checkpoint and document binding are
//! trusted fixtures. Only signed successors can change the stored decision.

use super::*;

const AUTHORITY_KEY: &[u8] = b"c62-authority-fixture";
const LOCAL_DEVICE: [u8; 32] = [0x44; 32];
const OTHER_DEVICE: [u8; 32] = [0x55; 32];

type Evidence = (Vec<u8>, Signature);

struct Checkpoint {
    identity: [u8; 32],
    generation: u64,
    sequence: u64,
    digest: [u8; 32],
    administrator: [u8; 32],
    key: PublicKey,
}

#[derive(Debug, PartialEq, Eq)]
enum AuthorityError {
    InvalidRevision,
    Storage,
    PendingUnavailable,
}

#[derive(Debug, PartialEq, Eq)]
enum Admission {
    Accepted,
    Replay,
    Fork,
}

#[derive(Debug, PartialEq, Eq)]
enum Publication {
    Recorded,
    DeviceRevoked,
    AuthorityFork,
}

#[derive(Clone, Copy)]
enum Batch {
    Combined,
    Separate,
}

impl Checkpoint {
    fn verify(
        &self,
        engine: &Engine,
        evidence: &Evidence,
    ) -> Result<Revocation<'static>, AuthorityError> {
        let (bytes, signature) = evidence;
        let revision = decode_candidate(bytes).ok_or(AuthorityError::InvalidRevision)?;
        if revision.identity != self.identity
            || revision.generation != self.generation
            || Some(revision.sequence) != self.sequence.checked_add(1)
            || revision.predecessor != self.digest
            || revision.issuer != self.administrator
            || ![LOCAL_DEVICE, OTHER_DEVICE].contains(&revision.device)
            || signature.kind() != CRYPTO_KIND_VLD0
        {
            return Err(AuthorityError::InvalidRevision);
        }
        let crypto = engine
            .api
            .crypto()
            .map_err(|_| AuthorityError::InvalidRevision)?;
        let suite = crypto
            .get(CRYPTO_KIND_VLD0)
            .ok_or(AuthorityError::InvalidRevision)?;
        match suite.verify(&self.key, bytes, signature) {
            Ok(true) => Ok(revision),
            _ => Err(AuthorityError::InvalidRevision),
        }
    }

    async fn accepted(&self, engine: &Engine) -> Result<Vec<Evidence>, AuthorityError> {
        let evidence = engine
            .table
            .load_json::<Vec<Evidence>>(SNAPSHOT, AUTHORITY_KEY)
            .await
            .map_err(|_| AuthorityError::Storage)?
            .unwrap_or_default();
        if evidence.len() > 2 || (evidence.len() == 2 && evidence[0].0 == evidence[1].0) {
            return Err(AuthorityError::InvalidRevision);
        }
        for item in &evidence {
            self.verify(engine, item)?;
        }
        Ok(evidence)
    }

    async fn admit(
        &self,
        engine: &mut Engine,
        candidate: Evidence,
    ) -> Result<Admission, AuthorityError> {
        self.verify(engine, &candidate)?;
        let mut accepted = self.accepted(engine).await?;
        if accepted.iter().any(|item| item.0 == candidate.0) {
            return Ok(Admission::Replay);
        }
        if accepted.len() == 2 {
            return Ok(Admission::Fork);
        }
        accepted.push(candidate);
        engine
            .table
            .store_json(SNAPSHOT, AUTHORITY_KEY, &accepted)
            .await
            .map_err(|_| AuthorityError::Storage)?;
        Ok(if accepted.len() == 2 {
            Admission::Fork
        } else {
            Admission::Accepted
        })
    }

    async fn submit_recording_only(
        &self,
        engine: &Engine,
        batch: Batch,
        mut record: impl FnMut(Vec<String>),
    ) -> Result<Publication, AuthorityError> {
        let evidence = self.accepted(engine).await?;
        match evidence.as_slice() {
            [_, _] => return Ok(Publication::AuthorityFork),
            [item] if self.verify(engine, item)?.device == LOCAL_DEVICE => {
                return Ok(Publication::DeviceRevoked);
            }
            _ => {}
        }
        // The single notes document and its author are bound by fixture setup.
        let mut edits = Vec::new();
        let count = engine
            .pending_revision_count()
            .await
            .map_err(|_| AuthorityError::PendingUnavailable)?;
        for index in 1..count {
            let contents = engine
                .recover_pending_revision(index)
                .await
                .map_err(|_| AuthorityError::PendingUnavailable)?
                .ok_or(AuthorityError::PendingUnavailable)?;
            edits.push(contents);
        }
        if edits.is_empty() {
            return Err(AuthorityError::PendingUnavailable);
        }
        match batch {
            Batch::Combined => record(edits),
            Batch::Separate => {
                for edit in edits {
                    record(vec![edit]);
                }
            }
        }
        Ok(Publication::Recorded)
    }
}

fn sign(engine: &Engine, revision: Revocation<'_>, key: &veilid_core::KeyPair) -> Evidence {
    let bytes = revision.encode();
    let signature = engine
        .api
        .crypto()
        .unwrap()
        .get(CRYPTO_KIND_VLD0)
        .unwrap()
        .sign(&key.key(), &key.secret(), &bytes)
        .unwrap();
    (bytes, signature)
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test)]
#[cfg_attr(not(target_arch = "wasm32"), tokio::test)]
async fn authenticated_revocation_blocks_recovered_offline_edits() {
    #[cfg(not(target_arch = "wasm32"))]
    let root = tempfile::tempdir().unwrap();
    #[cfg(target_arch = "wasm32")]
    let config = VeilidConfig {
        program_name: "VeiSpaceControlledAuthority".into(),
        namespace: "veispace_c62_controlled".into(),
        ..VeilidConfig::default()
    };
    #[cfg(not(target_arch = "wasm32"))]
    let config = {
        let mut config = VeilidConfig::new(
            "VeiSpaceControlledAuthority",
            "VeiSpace",
            "org",
            root.path().to_str(),
            None,
        );
        config.namespace = "veispace_c62_controlled".into();
        config.protected_store.always_use_insecure_storage = true;
        config
    };

    let mut engine = Engine::open(config.clone()).await.unwrap();
    let (key, wrong_key, digest) = {
        let crypto = engine.api.crypto().unwrap();
        let suite = crypto.get(CRYPTO_KIND_VLD0).unwrap();
        let digest = suite.generate_hash(b"VeiSpace synthetic accepted identity checkpoint");
        (
            suite.generate_keypair(),
            suite.generate_keypair(),
            digest.ref_value().as_ref().try_into().unwrap(),
        )
    };
    let checkpoint = Checkpoint {
        identity: FIXTURE.identity,
        generation: FIXTURE.generation,
        sequence: FIXTURE.sequence - 1,
        digest,
        administrator: FIXTURE.issuer,
        key: key.key(),
    };
    let revision = Revocation {
        predecessor: digest,
        ..FIXTURE
    };
    engine.create().await.unwrap();
    engine.edit("offline first").await.unwrap();
    engine.edit("offline second").await.unwrap();
    let pending = engine.table.load(PENDING, NOTE).await.unwrap();
    engine.shutdown().await;

    let mut engine = Engine::open(config.clone()).await.unwrap();
    for invalid in [
        sign(&engine, revision, &wrong_key),
        sign(
            &engine,
            Revocation {
                issuer: OTHER_DEVICE,
                ..revision
            },
            &key,
        ),
        sign(
            &engine,
            Revocation {
                sequence: checkpoint.sequence,
                ..revision
            },
            &key,
        ),
        sign(
            &engine,
            Revocation {
                predecessor: FIXTURE.predecessor,
                ..revision
            },
            &key,
        ),
    ] {
        assert_eq!(
            checkpoint.admit(&mut engine, invalid).await,
            Err(AuthorityError::InvalidRevision)
        );
    }
    let mut control_calls = Vec::new();
    assert_eq!(
        checkpoint
            .submit_recording_only(&engine, Batch::Combined, |edits| control_calls.push(edits))
            .await
            .unwrap(),
        Publication::Recorded
    );
    assert_eq!(control_calls, [vec!["offline first", "offline second"]]);
    control_calls.clear();
    assert_eq!(
        checkpoint
            .submit_recording_only(&engine, Batch::Separate, |edits| control_calls.push(edits))
            .await
            .unwrap(),
        Publication::Recorded
    );
    assert_eq!(
        control_calls,
        [vec!["offline first"], vec!["offline second"]]
    );
    control_calls.clear();

    let mut calls = Vec::new();
    let revocation = sign(&engine, revision, &key);
    assert_eq!(
        checkpoint
            .admit(&mut engine, revocation.clone())
            .await
            .unwrap(),
        Admission::Accepted
    );
    assert_eq!(
        checkpoint.admit(&mut engine, revocation).await.unwrap(),
        Admission::Replay
    );
    let alternative = sign(
        &engine,
        Revocation {
            device: OTHER_DEVICE,
            ..revision
        },
        &key,
    );
    engine.shutdown().await;

    let mut engine = Engine::open(config.clone()).await.unwrap();
    assert_eq!(
        checkpoint
            .submit_recording_only(&engine, Batch::Combined, |edits| calls.push(edits))
            .await
            .unwrap(),
        Publication::DeviceRevoked
    );
    assert_eq!(
        checkpoint
            .submit_recording_only(&engine, Batch::Separate, |edits| calls.push(edits))
            .await
            .unwrap(),
        Publication::DeviceRevoked
    );
    assert!(calls.is_empty());
    assert_eq!(
        engine.recover_pending_revision(1).await.unwrap().as_deref(),
        Some("offline first")
    );
    assert_eq!(
        engine.recover_pending_revision(2).await.unwrap().as_deref(),
        Some("offline second")
    );
    assert_eq!(engine.table.load(PENDING, NOTE).await.unwrap(), pending);

    assert_eq!(
        checkpoint.admit(&mut engine, alternative).await.unwrap(),
        Admission::Fork
    );
    engine.shutdown().await;
    let engine = Engine::open(config).await.unwrap();
    assert_eq!(
        checkpoint
            .submit_recording_only(&engine, Batch::Combined, |edits| calls.push(edits))
            .await
            .unwrap(),
        Publication::AuthorityFork
    );
    assert_eq!(
        checkpoint
            .submit_recording_only(&engine, Batch::Separate, |edits| calls.push(edits))
            .await
            .unwrap(),
        Publication::AuthorityFork
    );
    assert!(calls.is_empty());
    assert_eq!(engine.table.load(PENDING, NOTE).await.unwrap(), pending);
    engine.shutdown().await;
}
