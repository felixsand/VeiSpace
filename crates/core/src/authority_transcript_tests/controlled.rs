//! Controlled C62 authority window. The checkpoint and document binding are
//! trusted fixtures. Only signed successors can change the stored decision.

use super::*;

const AUTHORITY_KEY: &[u8] = b"c62-authority-fixture";
const LOCAL_DEVICE: [u8; 32] = [0x44; 32];
const OTHER_DEVICE: [u8; 32] = [0x55; 32];
const MAX_REVISIONS: usize = 32;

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
    MissingPredecessor,
    RevisionLimit,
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
    fn verify_signature(
        &self,
        engine: &Engine,
        evidence: &Evidence,
    ) -> Result<Revocation<'static>, AuthorityError> {
        let (bytes, signature) = evidence;
        let revision = decode_candidate(bytes).ok_or(AuthorityError::InvalidRevision)?;
        if revision.identity != self.identity
            || revision.generation != self.generation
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

    fn digest(&self, engine: &Engine, bytes: &[u8]) -> Result<[u8; 32], AuthorityError> {
        let crypto = engine
            .api
            .crypto()
            .map_err(|_| AuthorityError::InvalidRevision)?;
        let hash = crypto
            .get(CRYPTO_KIND_VLD0)
            .ok_or(AuthorityError::InvalidRevision)?
            .generate_hash(bytes);
        hash.ref_value()
            .as_ref()
            .try_into()
            .map_err(|_| AuthorityError::InvalidRevision)
    }

    async fn accepted(&self, engine: &Engine) -> Result<Vec<Evidence>, AuthorityError> {
        let evidence = engine
            .table
            .load_json::<Vec<Evidence>>(SNAPSHOT, AUTHORITY_KEY)
            .await
            .map_err(|_| AuthorityError::Storage)?
            .unwrap_or_default();
        if evidence.len() > MAX_REVISIONS
            || evidence
                .iter()
                .enumerate()
                .any(|(i, item)| evidence[..i].iter().any(|prior| prior.0 == item.0))
        {
            return Err(AuthorityError::InvalidRevision);
        }
        let mut window = crate::authority_window::AuthorityWindow::new(
            self.digest,
            self.sequence,
            MAX_REVISIONS,
        );
        for (index, item) in evidence.iter().enumerate() {
            let revision = self.verify_signature(engine, item)?;
            let result = window
                .admit(
                    self.digest(engine, &item.0)?,
                    revision.predecessor,
                    revision.sequence,
                )
                .map_err(|_| AuthorityError::InvalidRevision)?;
            if result == crate::authority_window::Admission::Fork && index + 1 != evidence.len() {
                return Err(AuthorityError::InvalidRevision);
            }
        }
        Ok(evidence)
    }

    async fn admit(
        &self,
        engine: &mut Engine,
        candidate: Evidence,
    ) -> Result<Admission, AuthorityError> {
        let revision = self.verify_signature(engine, &candidate)?;
        let mut accepted = self.accepted(engine).await?;
        if accepted.iter().any(|item| item.0 == candidate.0) {
            return Ok(Admission::Replay);
        }
        if accepted.len() >= MAX_REVISIONS {
            return Err(AuthorityError::RevisionLimit);
        }
        if accepted.iter().any(|item| {
            let Some(prior) = decode_candidate(&item.0) else {
                return true;
            };
            accepted.iter().any(|other| {
                other.0 != item.0
                    && decode_candidate(&other.0)
                        .is_some_and(|candidate| candidate.sequence == prior.sequence)
            })
        }) {
            return Ok(Admission::Fork);
        }
        use crate::authority_window::{Admission as WindowAdmission, AuthorityWindow, WindowError};
        let mut window = AuthorityWindow::new(self.digest, self.sequence, MAX_REVISIONS);
        for item in &accepted {
            let prior = self.verify_signature(engine, item)?;
            window
                .admit(
                    self.digest(engine, &item.0)?,
                    prior.predecessor,
                    prior.sequence,
                )
                .map_err(|_| AuthorityError::InvalidRevision)?;
        }
        let result = window
            .admit(
                self.digest(engine, &candidate.0)?,
                revision.predecessor,
                revision.sequence,
            )
            .map_err(|error| match error {
                WindowError::InvalidRevision => AuthorityError::InvalidRevision,
                WindowError::MissingPredecessor => AuthorityError::MissingPredecessor,
                WindowError::RevisionLimit => AuthorityError::RevisionLimit,
            })?;
        let already_forked = result == WindowAdmission::Fork;
        accepted.push(candidate);
        engine
            .table
            .store_json(SNAPSHOT, AUTHORITY_KEY, &accepted)
            .await
            .map_err(|_| AuthorityError::Storage)?;
        Ok(if already_forked {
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
        let mut sequences = Vec::new();
        let mut revisions = Vec::new();
        for item in &evidence {
            let revision = self.verify_signature(engine, item)?;
            if sequences.contains(&revision.sequence) {
                return Ok(Publication::AuthorityFork);
            }
            sequences.push(revision.sequence);
            revisions.push(revision);
        }
        if revisions
            .iter()
            .any(|revision| revision.device == LOCAL_DEVICE)
        {
            return Ok(Publication::DeviceRevoked);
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
    for (invalid, expected) in [
        (
            sign(&engine, revision, &wrong_key),
            AuthorityError::InvalidRevision,
        ),
        (
            sign(
                &engine,
                Revocation {
                    issuer: OTHER_DEVICE,
                    ..revision
                },
                &key,
            ),
            AuthorityError::InvalidRevision,
        ),
        (
            sign(
                &engine,
                Revocation {
                    sequence: checkpoint.sequence,
                    ..revision
                },
                &key,
            ),
            AuthorityError::InvalidRevision,
        ),
        (
            sign(
                &engine,
                Revocation {
                    predecessor: FIXTURE.predecessor,
                    ..revision
                },
                &key,
            ),
            AuthorityError::MissingPredecessor,
        ),
    ] {
        assert_eq!(checkpoint.admit(&mut engine, invalid).await, Err(expected));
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
        checkpoint
            .admit(&mut engine, revocation.clone())
            .await
            .unwrap(),
        Admission::Replay
    );
    let first_digest = checkpoint.digest(&engine, &revocation.0).unwrap();
    let second_bytes = Revocation {
        sequence: revision.sequence + 1,
        predecessor: first_digest,
        device: OTHER_DEVICE,
        ..revision
    }
    .encode();
    let second_digest = checkpoint.digest(&engine, &second_bytes).unwrap();
    let second = sign(
        &engine,
        Revocation {
            sequence: revision.sequence + 1,
            predecessor: first_digest,
            device: OTHER_DEVICE,
            ..revision
        },
        &key,
    );
    let third = sign(
        &engine,
        Revocation {
            sequence: revision.sequence + 2,
            predecessor: second_digest,
            device: OTHER_DEVICE,
            ..revision
        },
        &key,
    );
    assert_eq!(
        checkpoint.admit(&mut engine, third.clone()).await,
        Err(AuthorityError::MissingPredecessor)
    );
    assert_eq!(
        checkpoint.admit(&mut engine, second).await.unwrap(),
        Admission::Accepted
    );
    assert_eq!(
        checkpoint.admit(&mut engine, third).await.unwrap(),
        Admission::Accepted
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
