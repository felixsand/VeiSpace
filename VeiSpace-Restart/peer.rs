use std::{sync::Arc, time::Duration};
use veilid_core::{
    api_startup, DHTReportScope, DHTSchema, VeilidAPI, VeilidConfig, CRYPTO_KIND_VLD0,
};
const HOSTS: [&str; 2] = ["bootstrap-1.veilid.net:5150", "bootstrap-2.veilid.net:5150"];
async fn start(root: &str, name: &str) -> Option<VeilidAPI> {
    let path = std::path::Path::new(root).join(name);
    let mut cfg = VeilidConfig::new("VeiSpaceLiveProbe", "VeiSpace", "org", path.to_str(), None);
    cfg.namespace = name.to_owned();
    cfg.network.upnp = false;
    cfg.network.routing_table.bootstrap = HOSTS.iter().map(|h| format!("tcp://{h}")).collect();
    cfg.protected_store.always_use_insecure_storage = true;
    api_startup(Arc::new(|_| {}), cfg).await.ok()
}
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

use loro::{ExportMode, LoroDoc};
use veilid_core::{
    BareSharedSecret, BareSignature, CryptoSystem, KeyPair, Nonce, PublicKey, SharedSecret,
    Signature,
};
type R<T> = Result<T, &'static str>;
fn signed(s: &dyn CryptoSystem, id: &KeyPair, body: &[u8]) -> R<Vec<u8>> {
    Ok(s.sign(&id.key(), &id.secret(), body)
        .map_err(|_| "sign")?
        .ref_value()
        .as_ref()
        .to_vec())
}
fn check(s: &dyn CryptoSystem, key: &PublicKey, body: &[u8], sig: &[u8]) -> bool {
    sig.len() == 64
        && s.verify(
            key,
            body,
            &Signature::new(CRYPTO_KIND_VLD0, BareSignature::new(sig)),
        )
        .unwrap_or(false)
}
async fn save(api: &VeilidAPI, label: &[u8], bytes: &[u8]) -> R<Vec<u8>> {
    let store = api.table_store().map_err(|_| "table store")?;
    let t = store
        .open("synthetic_exchange", 1)
        .await
        .map_err(|_| "open table")?;
    t.store(0, label, bytes).await.map_err(|_| "write table")?;
    drop(t);
    let t = store
        .open("synthetic_exchange", 1)
        .await
        .map_err(|_| "reopen table")?;
    let value = t
        .load(0, label)
        .await
        .map_err(|_| "load table")?
        .ok_or("missing saved value")?;
    if value != bytes {
        return Err("table mismatch");
    }
    Ok(value)
}
use std::{
    fs,
    path::{Path, PathBuf},
};
use veilid_core::{RecordKey, RoutingContext};
fn publish_file(path: &Path, data: &[u8]) -> R<()> {
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, data).map_err(|_| "fixture write")?;
    fs::rename(tmp, path).map_err(|_| "fixture rename")
}
async fn wait_file(path: &Path, max: usize) -> R<Vec<u8>> {
    for _ in 0..1800 {
        if path.exists() {
            let f = fs::File::open(path).map_err(|_| "fixture open")?;
            use std::io::Read;
            let mut data = vec![];
            f.take(max as u64 + 1)
                .read_to_end(&mut data)
                .map_err(|_| "fixture read")?;
            if data.is_empty() || data.len() > max {
                return Err("fixture size");
            }
            return Ok(data);
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    Err("contact or fixture timeout")
}
struct Link {
    route: RoutingContext,
    own: RecordKey,
    remote: RecordKey,
    mock: Option<PathBuf>,
    me: String,
    other: String,
}
impl Link {
    async fn send(&self, slot: u32, data: &[u8]) -> R<()> {
        if data.is_empty() || data.len() > 16384 {
            return Err("send size");
        }
        let r = &self.route;
        if r.set_dht_value(self.own.clone(), slot, data.to_vec(), None)
            .await
            .map_err(|_| "DHT write")?
            .is_some()
        {
            return Err("unexpected newer value");
        }
        let report = r
            .inspect_dht_record(self.own.clone(), None, DHTReportScope::Local)
            .await
            .map_err(|_| "inspect")?;
        let queued = report.offline_subkeys().data().contains(slot);
        if let Some(dir) = &self.mock {
            if !queued {
                return Err("expected offline write");
            }
            let value = r
                .get_dht_value(self.own.clone(), slot, false)
                .await
                .map_err(|_| "local read")?
                .ok_or("missing")?;
            return publish_file(&dir.join(format!("{}-{slot}", self.me)), value.data());
        }
        if queued {
            return Err("queued only");
        }
        Ok(())
    }
    async fn recv(&self, slot: u32) -> R<Vec<u8>> {
        if let Some(dir) = &self.mock {
            return wait_file(&dir.join(format!("{}-{slot}", self.other)), 16384).await;
        }
        let r = &self.route;
        let mut opened = false;
        for attempt in 0..24 {
            if attempt > 0 {
                tokio::time::sleep(Duration::from_secs(3)).await;
            }
            if !opened {
                if let Ok(d) = r.open_dht_record(self.remote.clone(), None).await {
                    if d.key() != self.remote || d.schema() != DHTSchema::dflt(2).unwrap() {
                        return Err("unexpected remote record");
                    }
                    opened = true;
                } else {
                    continue;
                }
            }
            if let Ok(Some(v)) = r.get_dht_value(self.remote.clone(), slot, true).await {
                let bytes = v.data();
                if bytes.is_empty() || bytes.len() > 16384 {
                    return Err("remote size");
                }
                r.close_dht_record(self.remote.clone())
                    .await
                    .map_err(|_| "close remote")?;
                return Ok(bytes.to_vec());
            }
        }
        Err("remote value unavailable")
    }
}
const SAMPLES: [&str; 3] = [
    "Meet at the trailhead at 09:00.",
    "Bring a notebook and a pencil.",
    "The ferry leaves at noon.",
];
const SLOT: &str = "preview_test_only_v1";
async fn profile(api: &VeilidAPI) -> R<KeyPair> {
    let ca = api.crypto().map_err(|_| "crypto")?;
    let s = ca.get(CRYPTO_KIND_VLD0).ok_or("crypto suite")?;
    let vault = api.protected_store().map_err(|_| "profile vault")?;
    let db = api
        .table_store()
        .map_err(|_| "profile store")?
        .open("preview_profile", 1)
        .await
        .map_err(|_| "profile table")?;
    let prior = db
        .load_json::<PublicKey>(0, b"identity")
        .await
        .map_err(|_| "profile record")?;
    let secret = vault
        .load_user_secret(SLOT)
        .map_err(|_| "profile secret")?
        .map(zeroize::Zeroizing::new);
    let id: KeyPair = match (prior, secret) {
        (None, None) => {
            if db
                .load(0, b"last")
                .await
                .map_err(|_| "profile read")?
                .is_some()
            {
                return Err("missing profile");
            }
            let id = s.generate_keypair();
            let encoded = zeroize::Zeroizing::new(id.to_string());
            vault
                .save_user_secret(SLOT, encoded.as_bytes())
                .map_err(|_| "profile save")?;
            db.store_json(0, b"identity", &id.key())
                .await
                .map_err(|_| "profile save")?;
            id
        }
        (Some(key), Some(bytes)) => {
            let id = std::str::from_utf8(&bytes)
                .map_err(|_| "invalid profile")?
                .parse::<KeyPair>()
                .map_err(|_| "invalid profile")?;
            if id.key() != key || !s.validate_keypair(&key, &id.secret()).unwrap_or(false) {
                return Err("profile mismatch");
            }
            id
        }
        _ => return Err("incomplete profile"),
    };
    Ok(id)
}
async fn archive(api: &VeilidAPI, id: &KeyPair, write: Option<&[u8]>) -> R<Option<usize>> {
    let db = api
        .table_store()
        .map_err(|_| "archive")?
        .open("preview_profile", 1)
        .await
        .map_err(|_| "archive open")?;
    let ca = api.crypto().map_err(|_| "crypto")?;
    let s = ca.get(CRYPTO_KIND_VLD0).ok_or("crypto suite")?;
    let transcript = |bytes: &[u8]| [b"fixture.saved.sample.v1".as_slice(), bytes].concat();
    if let Some(snapshot) = write {
        if snapshot.is_empty() || snapshot.len() > 16384 {
            return Err("archive limit");
        }
        let mut record = signed(&*s, id, &transcript(snapshot))?;
        record.extend_from_slice(snapshot);
        db.store(0, b"last", &record)
            .await
            .map_err(|_| "archive write")?;
    }
    let Some(record) = db.load(0, b"last").await.map_err(|_| "archive read")? else {
        if write.is_some() {
            return Err("archive missing");
        }
        return Ok(None);
    };
    if record.len() <= 64 || record.len() > 16448 {
        return Err("archive length");
    }
    let (signature, bytes) = record.split_at(64);
    if !check(&*s, &id.key(), &transcript(bytes), signature)
        || write.is_some_and(|expected| bytes != expected)
    {
        return Err("archive validation");
    }
    let doc = LoroDoc::from_snapshot(bytes).map_err(|_| "archive restoration")?;
    let text = doc.get_text("body").to_string();
    SAMPLES
        .iter()
        .position(|v| *v == text)
        .map(Some)
        .ok_or("unknown archived sample")
}

async fn run(
    api: &VeilidAPI,
    vault: &VeilidAPI,
    id: KeyPair,
    dir: &Path,
    is_a: bool,
    local: bool,
    manual: bool,
) -> R<()> {
    let (me, other) = if is_a { ("A", "B") } else { ("B", "A") };
    if !local {
        api.attach().await.map_err(|_| "attach")?;
        for i in 0..=120 {
            let state = api.get_state().await.map_err(|_| "state")?.attachment;
            if state.public_internet_ready {
                println!("{me}: routing ready");
                break;
            }
            if i == 120 {
                return Err("routing timeout");
            }
            if i % 20 == 0 {
                println!("{me}: waiting for routing, peers={}", state.live_peer_count)
            }
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
    }
    let c = api.crypto().map_err(|_| "crypto")?;
    let suite = c.get(CRYPTO_KIND_VLD0).ok_or("crypto suite")?;
    let s = &*suite;

    let dh = s.generate_keypair();
    let route = api.routing_context().map_err(|_| "routing context")?;
    let own = route
        .create_dht_record(CRYPTO_KIND_VLD0, DHTSchema::dflt(2).unwrap(), None)
        .await
        .map_err(|_| "create")?
        .key();
    let card = format!("VS1|{me}|{}|{}|{}", id.key(), dh.key(), own);
    let remote = if manual {
        println!("Copy this temporary contact card to the other terminal via a trusted channel. Do not post it here.\n{card}\nPaste the other contact card and press Return:");
        use std::io::{BufRead, Read};
        let mut line = String::new();
        std::io::stdin()
            .lock()
            .take(1025)
            .read_line(&mut line)
            .map_err(|_| "card input")?;
        if line.len() > 1024 {
            return Err("card size");
        }
        line.trim().to_owned()
    } else {
        publish_file(&dir.join(format!("card-{me}")), card.as_bytes())?;
        String::from_utf8(wait_file(&dir.join(format!("card-{other}")), 1024).await?)
            .map_err(|_| "invalid contact")?
    };
    let parts = remote.split('|').collect::<Vec<_>>();
    if parts.len() != 5 || parts[0] != "VS1" || parts[1] != other {
        return Err("wrong contact");
    }
    let peer = parts[2].parse::<PublicKey>().map_err(|_| "signing key")?;
    let peer_dh = parts[3].parse::<PublicKey>().map_err(|_| "DH key")?;
    let remote_key = parts[4].parse::<RecordKey>().map_err(|_| "record key")?;
    if peer == id.key()
        || peer_dh == dh.key()
        || peer == peer_dh
        || remote_key == own
        || peer.kind() != CRYPTO_KIND_VLD0
        || peer_dh.kind() != CRYPTO_KIND_VLD0
    {
        return Err("invalid peer");
    }
    let link = Link {
        route,
        own,
        remote: remote_key,
        mock: local.then(|| dir.to_owned()),
        me: me.into(),
        other: other.into(),
    };
    let mut context = Vec::new();
    let cards = if is_a {
        (&card, &remote)
    } else {
        (&remote, &card)
    };
    ciborium::into_writer(&("fixture.invitation.reader.split.v1", cards), &mut context)
        .map_err(|_| "context")?;
    // Bind both temporary cards without transmitting their full contents.
    let mut context = s.generate_hash(&context).ref_value().as_ref().to_vec();
    let shared = s
        .generate_shared_secret(&peer_dh, &dh.secret(), &context)
        .map_err(|_| "DH")?;
    let samples = SAMPLES;
    let choice = std::env::args()
        .nth(4)
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(0);
    let text = samples.get(choice).ok_or("sample")?;
    println!("{me}: contact loaded, waiting for exchange");
    if is_a {
        let (x, owner, ax, a) = (s, id, shared, api);
        let challenge = zeroize::Zeroizing::new(x.random_bytes(32));
        let n = x.random_nonce();
        let cipher = x
            .encrypt_aead(&challenge, &n, &ax, Some(&context))
            .map_err(|_| "challenge")?;
        let mut offer = [context.as_slice(), n.as_ref(), &cipher].concat();
        let sig = signed(x, &owner, &offer)?;
        offer.extend(sig);
        println!("1/4 A to B: signed reader invitation");
        link.send(0, &offer).await?;
        println!("OFFER_SENT");
        let body = &offer[..offer.len() - 64];
        let acceptance = |bytes: &[u8]| [b"fixture.accept".as_slice(), body, bytes].concat();
        let proof = link.recv(0).await?;
        if !check(x, &peer, &acceptance(&challenge), &proof) {
            return Err("acceptance proof");
        }
        let admission = save(a, b"admitted", &proof).await?;
        context.extend(admission);
        let doc = LoroDoc::new();

        doc.get_text("body").insert(0, *text).map_err(|_| "edit")?;
        let snapshot = doc.export(ExportMode::Snapshot).map_err(|_| "snapshot")?;
        let key = x.random_shared_secret();
        let nonce = x.random_nonce();
        let wrapped = x
            .encrypt_aead(key.ref_value().as_ref(), &nonce, &ax, Some(&context))
            .map_err(|_| "wrap")?;
        let envelope = [context.as_slice(), nonce.as_ref(), &wrapped].concat();
        let proof = x
            .sign(&owner.key(), &owner.secret(), &envelope)
            .map_err(|_| "envelope sign")?;
        let wire = encode_envelope(&nonce, &wrapped, &proof);
        let n = x.random_nonce();
        let ciphertext = x
            .encrypt_aead(&snapshot, &n, &key, Some(&wire))
            .map_err(|_| "encrypt")?;
        let mut packet = [wire.as_slice(), n.as_ref(), &ciphertext].concat();
        let signature = signed(x, &owner, &packet)?;
        packet.extend(signature);
        println!("3/4 A to B: encrypted Loro snapshot and recipient envelope");
        link.send(1, &packet).await?;
        let receipt =
            |bytes: &[u8]| [b"fixture.receipt".as_slice(), &context, &packet, bytes].concat();
        let ack = link.recv(1).await?;
        if !check(x, &peer, &receipt(&snapshot), &ack)
            || check(x, &peer, &receipt(b"different"), &ack)
        {
            return Err("receipt");
        }
        save(a, b"receipt", &ack).await?;
        println!("A: verified signed receipt for the exact snapshot");
    } else {
        let (y, reader, by, b) = (s, id, shared, api);
        let received = link.recv(0).await?;
        if received.len() != context.len() + 24 + 48 + 64 || !received.starts_with(&context) {
            return Err("offer shape");
        }
        let (body, proof) = received.split_at(received.len() - 64);
        if !check(y, &peer, body, proof) || check(y, &reader.key(), body, proof) {
            return Err("offer proof");
        }
        let (nonce, encrypted) = body[context.len()..].split_at(24);
        let wrong = y
            .generate_shared_secret(&peer_dh, &y.generate_keypair().secret(), &context)
            .map_err(|_| "wrong DH")?;
        if y.decrypt_aead(encrypted, &Nonce::new(nonce), &wrong, Some(&context))
            .is_ok()
        {
            return Err("wrong recipient accepted");
        }
        let answer = zeroize::Zeroizing::new(
            y.decrypt_aead(encrypted, &Nonce::new(nonce), &by, Some(&context))
                .map_err(|_| "recipient proof")?,
        );
        let acceptance = |bytes: &[u8]| [b"fixture.accept".as_slice(), body, bytes].concat();
        if manual {
            use std::io::{BufRead, Read};
            println!("Verified reader invitation. Type ACCEPT to receive the synthetic note.");
            let mut answer = String::new();
            std::io::stdin()
                .lock()
                .take(32)
                .read_line(&mut answer)
                .map_err(|_| "input")?;
            if answer.trim() != "ACCEPT" {
                return Err("invitation declined");
            }
        }
        let response = signed(y, &reader, &acceptance(&answer))?;
        let response = save(b, b"accepted", &response).await?;
        println!("2/4 B to A: saved acceptance and possession proof");
        link.send(0, &response).await?;
        println!("ACCEPTED");
        context.extend(response);
        let packet = link.recv(1).await?;
        if packet.len() < 144 + 24 + 16 + 64 {
            return Err("short note");
        }
        let (data, sig) = packet.split_at(packet.len() - 64);
        if !check(y, &peer, data, sig) || check(y, &peer, &data[1..], sig) {
            return Err("snapshot proof");
        }
        let (header, rest) = data.split_at(144);
        let (n, w, p) = decode_envelope(header).ok_or("envelope format")?;
        let transcript = [context.as_slice(), n.as_ref(), w].concat();
        if !y.verify(&peer, &transcript, &p).unwrap_or(false) {
            return Err("envelope signature");
        }
        let raw = zeroize::Zeroizing::new(
            y.decrypt_aead(w, &n, &by, Some(&context))
                .map_err(|_| "unwrap")?,
        );
        if raw.len() != 32 {
            return Err("key size");
        }
        let k = SharedSecret::new(CRYPTO_KIND_VLD0, BareSharedSecret::new(raw.as_slice()));
        let (nonce, cipher) = rest.split_at(24);
        let plain = y
            .decrypt_aead(cipher, &Nonce::new(nonce), &k, Some(header))
            .map_err(|_| "decrypt")?;

        let saved = save(b, b"snapshot", &plain).await?;
        let doc = LoroDoc::from_snapshot(&saved).map_err(|_| "restore")?;
        let recovered = doc.get_text("body").to_string();
        let Some(index) = samples.iter().position(|v| *v == recovered) else {
            return Err("note mismatch");
        };
        if archive(vault, &reader, Some(&saved)).await? != Some(index) {
            return Err("archive mismatch");
        }
        println!("SAMPLE {index}");
        let receipt =
            |bytes: &[u8]| [b"fixture.receipt".as_slice(), &context, &packet, bytes].concat();
        let ack = signed(y, &reader, &receipt(&saved))?;
        println!("4/4 B to A: signed receipt after table reopen and text verification");
        link.send(1, &ack).await?;
        println!("B: restored synthetic note and sent signed receipt");
    }
    link.route
        .close_dht_record(link.own)
        .await
        .map_err(|_| "close writer")?;
    Ok(())
}
#[tokio::main(flavor = "multi_thread", worker_threads = 2)]
async fn main() -> R<()> {
    let args: Vec<String> = std::env::args().collect();
    let dir = Path::new(&args[1]);
    let me = &args[2];
    let vault = start(&args[5], &format!("vault_{me}"))
        .await
        .ok_or("profile startup")?;
    let result = async {
        let id = profile(&vault).await?;
        if args[3] == "inspect" {
            if let Some(index) = archive(&vault, &id, None).await? {
                println!("LAST {index}");
            } else {
                println!("EMPTY");
            }
            return Ok(());
        }
        let api = start(&args[1], me).await.ok_or("node startup")?;
        let result = tokio::time::timeout(
            Duration::from_secs(480),
            run(
                &api,
                &vault,
                id,
                dir,
                me == "A",
                args[3] == "--local" || args[3] == "--test-cards",
                args[3] == "send" || args[3] == "receive" || args[3] == "--test-cards",
            ),
        )
        .await;
        api.shutdown().await;
        result.map_err(|_| "session timeout")?
    }
    .await;
    vault.shutdown().await;
    result
}
