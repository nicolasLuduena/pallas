use pallas_crypto::key::ed25519::{PublicKey, SecretKey, SecretKeyExtended, Signature};
use std::io::BufRead;

mod bip32;

fn bytes(s: &str) -> Vec<u8> {
    if s == "-" { vec![] } else { hex::decode(s).unwrap() }
}

fn text(b: &[u8]) -> String {
    if b.is_empty() { "-".into() } else { hex::encode(b) }
}

/// SplitMix64, so that runs repeat.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn array<const N: usize>(&mut self) -> [u8; N] {
        std::array::from_fn(|_| self.next() as u8)
    }

    fn vec(&mut self, n: usize) -> Vec<u8> {
        (0..n).map(|_| self.next() as u8).collect()
    }
}

/// Appends the verdicts of `PublicKey::verify_strict` and `PublicKey::verify` to each line of stdin.
fn verify() {
    println!("# label message key signature libsodium donna pallas_verify_strict pallas_verify");
    println!("# From oracle/crypto: ed25519_cases.py | verdicts.c | main.rs verify. `-` is empty; 1 accepts.");
    for line in std::io::stdin().lock().lines() {
        let line = line.unwrap();
        let f: Vec<&str> = line.split(' ').collect();
        let (m, k, s) = (bytes(f[1]), bytes(f[2]), bytes(f[3]));
        let (strict, plain) = match (PublicKey::try_from(&k[..]), Signature::try_from(&s[..])) {
            (Ok(k), Ok(s)) => (k.verify_strict(&m, &s), k.verify(&m, &s)),
            _ => (false, false),
        };
        println!("{line} {} {}", strict as u8, plain as u8);
    }
}

fn sign() {
    println!("# kind secret message public-key signature, from Pallas: oracle/crypto/src/main.rs sign");
    let mut rng = Rng(1);
    for i in 0..60 {
        let message = match i {
            0..=5 => rng.vec(i),
            _ => { let n = rng.next() as usize % 300; rng.vec(n) }
        };
        let seed: [u8; 32] = match i { 0 => [0; 32], 1 => [255; 32], _ => rng.array() };
        let k = SecretKey::from(seed);
        println!("seed {} {} {} {}", text(&seed), text(&message), k.public_key(), k.sign(&message));
        let mut raw: [u8; 64] = match i { 0 => [0; 64], 1 => [255; 64], _ => rng.array() };
        raw[0] &= 0b1111_1000;
        raw[31] = raw[31] & 0b0011_1111 | 0b0100_0000;
        let k = SecretKeyExtended::from_bytes(raw).unwrap();
        println!("extended {} {} {} {}", text(&raw), text(&message), k.public_key(), k.sign(&message));
    }
}

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("verify") => verify(),
        Some("sign") => sign(),
        Some("bip32") => bip32::print(),
        _ => panic!("verify | sign | bip32"),
    }
}
