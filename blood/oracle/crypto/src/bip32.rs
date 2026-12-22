use crate::{text, Rng};
use ed25519_bip32::{DerivationScheme::V2, Signature, XPrv, XPub};

const HARD: u32 = 0x8000_0000;

/// One child each way: from the private key, and from the public key alone.
fn step(parent: &XPrv, index: u32) -> XPrv {
    let child = parent.derive(V2, index);
    println!("private {parent} {index} {child} {}", child.public());
    let from_public = parent.public().derive(V2, index);
    match &from_public {
        Ok(x) => assert_eq!(*x, child.public()),
        Err(_) => assert!(index >= HARD),
    }
    println!("public {} {index} {}", parent.public(), from_public.map_or("-".into(), |x| x.to_string()));
    child
}

pub fn print() {
    println!("# From the ed25519-bip32 crate 0.4.3: oracle/crypto/src/bip32.rs. `-` is a refusal.");
    println!("# private xprv index child-xprv child-xpub | public xpub index child-xpub | sign xprv message signature");
    let mut rng = Rng(32);
    let indices = [0, 1, 2, 255, 256, 65_535, 65_536, 16_777_216, HARD - 1, HARD, HARD + 1, HARD + 1852, u32::MAX];
    for _ in 0..4 {
        let root = XPrv::normalize_bytes_force3rd(rng.array());
        for index in indices {
            step(&root, index);
        }
        let mut key = root;
        for index in [HARD + 1852, HARD + 1815, HARD, 0, rng.next() as u32 % HARD] {
            key = step(&key, index);
            let message = rng.vec(20);
            let signature: Signature<()> = key.sign(&message);
            println!("sign {key} {} {signature}", text(&message));
        }
    }
    for _ in 0..40 {
        let root = XPrv::normalize_bytes_ed25519(rng.array());
        step(&root, rng.next() as u32);
    }
    // The longest carries, and scalars that leave the clamped range when they grow.
    for fill in [0x00, 0xff] {
        let mut raw = [fill; 96];
        for last in [0x40, 0x5f, 0x7f] {
            raw[0] = fill & 0xf8;
            raw[31] = last;
            let mut key = XPrv::from_bytes_verified(raw).unwrap();
            for index in [0, HARD, HARD - 1] {
                key = step(&key, index);
            }
        }
    }
    // Public parents that are not good points: off the curve, small order, non-canonical.
    for (first, last) in [(2, 0), (0, 0), (1, 0), (1, 0x80), (0, 0x80), (0xed, 0x7f), (0xee, 0x7f), (0xec, 0x7f), (0xf0, 0x7f), (0xff, 0xff)] {
        let mut raw = [if first > 0x7f { 0xff } else { 0 }; 64];
        raw[0] = first;
        raw[31] = last;
        raw[32..].copy_from_slice(&rng.array::<32>());
        let parent = XPub::from_bytes(raw);
        for index in [0, 7, HARD] {
            println!("public {parent} {index} {}", parent.derive(V2, index).map_or("-".into(), |x| x.to_string()));
        }
    }
    for _ in 0..30 {
        let parent = XPub::from_bytes(rng.array());
        println!("public {parent} 5 {}", parent.derive(V2, 5).map_or("-".into(), |x| x.to_string()));
    }
}
