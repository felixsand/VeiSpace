//! Synthetic G1 review vectors only; not a production recovery API.
use hkdf::Hkdf;
use sha2::Sha256;
use zeroize::Zeroizing;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen_test::wasm_bindgen_test;

const SALT: &[u8] = b"veispace.fixture.recovery.v1";
pub(super) const ROOT: &[u8] = b"root-signing-seed";
const OTHER: &[u8] = b"other-purpose";

pub(super) fn derive(entropy: &[u8; 32], purpose: &[u8]) -> Zeroizing<[u8; 32]> {
    let mut output = Zeroizing::new([0; 32]);
    Hkdf::<Sha256>::new(Some(SALT), entropy)
        .expand(purpose, &mut output[..])
        .expect("fixed-length fixture output");
    output
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test)]
#[cfg_attr(not(target_arch = "wasm32"), test)]
fn candidate_recovery_known_answers() {
    let entropy = Zeroizing::new(core::array::from_fn(|i| i as u8));
    let root = derive(&entropy, ROOT);
    let other = derive(&entropy, OTHER);
    let expected_root = [
        0x90, 0x35, 0x8a, 0x1e, 0xb8, 0x47, 0x5b, 0xe4, 0x6c, 0x31, 0x1c, 0x3c, 0xcd, 0xd2, 0x5c,
        0x0c, 0x6e, 0x35, 0x74, 0xef, 0x96, 0xf6, 0xdd, 0x33, 0x19, 0xdd, 0xb1, 0xfa, 0x51, 0x01,
        0xd4, 0x02,
    ];
    let expected_other = [
        0x01, 0x5e, 0xb7, 0x93, 0xf6, 0x0c, 0x49, 0xe4, 0x8f, 0x89, 0xe8, 0x1a, 0x75, 0x47, 0xf2,
        0x5e, 0xf4, 0x8f, 0xc6, 0x4b, 0x09, 0x9b, 0x18, 0x86, 0xaf, 0xdc, 0x33, 0x34, 0x1b, 0xf7,
        0x61, 0x43,
    ];
    assert!(*root == expected_root);
    assert!(*other == expected_other);
    assert!(*root == *derive(&entropy, ROOT));
    assert!(*root != *other);
    let mut changed = Zeroizing::new(*entropy);
    changed[0] ^= 1;
    assert!(*root != *derive(&changed, ROOT));
}

// Candidate canonical English representation. No user-facing API.
pub(super) fn recover_phrase(phrase: &str) -> Option<Zeroizing<[u8; 32]>> {
    if phrase.len() > 215
        || phrase.split(' ').count() != 24
        || !phrase.bytes().all(|b| b.is_ascii_lowercase() || b == b' ')
        || phrase.split(' ').any(str::is_empty)
    {
        return None;
    }
    let mnemonic = bip39::Mnemonic::parse_in_normalized(bip39::Language::English, phrase).ok()?;

    let (entropy, len) = mnemonic.to_entropy_array();
    let entropy = Zeroizing::new(entropy);

    if len != 32 {
        return None;
    }

    let mut recovered = Zeroizing::new([0u8; 32]);
    recovered.copy_from_slice(&entropy[..32]);
    Some(recovered)
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test)]
#[cfg_attr(not(target_arch = "wasm32"), test)]
fn candidate_mnemonic_roundtrip_and_rejection() {
    let entropy = Zeroizing::new([0u8; 32]);
    let mnemonic = bip39::Mnemonic::from_entropy_in(bip39::Language::English, &entropy[..])
        .expect("synthetic 256-bit entropy");
    let phrase = Zeroizing::new(mnemonic.to_string());
    let expected = format!("{}art", "abandon ".repeat(23));
    assert!(*phrase == expected);
    let recovered = recover_phrase(&phrase).expect("valid synthetic phrase");
    assert!(*recovered == *entropy);
    assert!(*derive(&recovered, ROOT) == *derive(&entropy, ROOT));
    let invalid_checksum = "abandon ".repeat(24).trim_end().to_owned();
    assert!(recover_phrase(&invalid_checksum).is_none());
    assert!(recover_phrase(&phrase.replace("art", "unknownword")).is_none());
    assert!(recover_phrase(&phrase.replace(" ", "  ")).is_none());
    assert!(recover_phrase(&phrase.to_uppercase()).is_none());
    assert!(recover_phrase(&phrase.replace(" ", "\u{00a0}")).is_none());
    assert!(recover_phrase(&format!(" {}", phrase.as_str())).is_none());
    assert!(recover_phrase(&"abandon ".repeat(12)).is_none());
    assert!(recover_phrase(&"a".repeat(216)).is_none());
}

// OS/browser entropy only; no deterministic fallback on failure.
fn fresh_entropy() -> Result<Zeroizing<[u8; 32]>, getrandom::Error> {
    let mut entropy = Zeroizing::new([0u8; 32]);
    getrandom::getrandom(&mut entropy[..])?;
    Ok(entropy)
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test)]
#[cfg_attr(not(target_arch = "wasm32"), test)]
fn candidate_random_recovery_roundtrip() {
    let entropy = fresh_entropy().expect("platform entropy unavailable");
    let independent = fresh_entropy().expect("platform entropy unavailable");
    assert!(*entropy != *independent);
    let mnemonic = bip39::Mnemonic::from_entropy_in(bip39::Language::English, &entropy[..])
        .expect("256-bit entropy");
    let phrase = Zeroizing::new(mnemonic.to_string());
    let recovered = recover_phrase(&phrase).expect("generated phrase must recover");
    assert!(*recovered == *entropy);
    assert!(*derive(&recovered, ROOT) == *derive(&entropy, ROOT));
    assert!(*derive(&independent, ROOT) != *derive(&entropy, ROOT));
}
