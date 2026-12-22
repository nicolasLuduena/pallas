//! Prints `pkg/digest/vectors/lengths.txt`: `<length> <ripemd160> <keccak256>` for messages of
//! 0..=300 bytes where byte i is (31 i + length) mod 256.

use ripemd::{Digest, Ripemd160};
use sha3::Keccak256;

fn main() {
    for len in 0..=300usize {
        let m: Vec<u8> = (0..len).map(|i| (31 * i + len) as u8).collect();
        println!("{len} {} {}", hex::encode(Ripemd160::digest(&m)), hex::encode(Keccak256::digest(&m)));
    }
}
