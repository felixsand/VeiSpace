//! Synthetic G1 review vectors only; not a production recovery API.
use hkdf::Hkdf;
use sha2::Sha256;
use zeroize::Zeroizing;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen_test::wasm_bindgen_test;

const SALT: &[u8] = b"veispace.fixture.recovery.v1";
const ROOT: &[u8] = b"root-signing-seed";
const OTHER: &[u8] = b"other-purpose";

fn derive(entropy: &[u8; 32], purpose: &[u8]) -> Zeroizing<[u8; 32]> {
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
