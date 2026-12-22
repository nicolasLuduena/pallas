//! Prints `pkg/digest/vectors/lengths.txt`: `<length> <ripemd160> <keccak256>` for messages of
//! 0..=300 bytes where byte i is (31 i + length) mod 256. Each digest comes from RustCrypto and
//! from cryptoxide, which amaru-uplc (Pallas' Plutus machine) uses, and the two must agree.

use ripemd::{Digest, Ripemd160};
use sha3::Keccak256;

fn xoxide(d: &mut dyn cryptoxide::digest::Digest, m: &[u8]) -> String {
    let mut out = vec![0; d.output_bytes()];
    d.input(m);
    d.result(&mut out);
    hex::encode(out)
}

fn main() {
    for len in 0..=300usize {
        let m: Vec<u8> = (0..len).map(|i| (31 * i + len) as u8).collect();
        let (r, k) = (hex::encode(Ripemd160::digest(&m)), hex::encode(Keccak256::digest(&m)));
        assert_eq!(r, xoxide(&mut cryptoxide::ripemd160::Ripemd160::new(), &m));
        assert_eq!(k, xoxide(&mut cryptoxide::sha3::Keccak256::new(), &m));
        println!("{len} {r} {k}");
    }
}
