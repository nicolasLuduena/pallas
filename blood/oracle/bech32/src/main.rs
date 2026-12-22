//! Differential vectors for `pkg/bech32`, from the crates Rust Pallas uses.
//!
//! `cargo run -- <cases> <seed> <out-dir>` writes `bech32_diff.tsv` and `cip14_diff.tsv`.
//!
//! bech32_diff columns: text, what the crate's `decode` answers (`hrp:hex` or `err`), and why the
//! port must refuse a string the crate accepts (`padding`), or accept one it refuses (`length`);
//! `-` when both must agree.

#[path = "../../../../pallas-bech32/src/cip14.rs"]
#[allow(dead_code)]
mod cip14;

use bech32::{u5, Variant};
use std::fmt::Write;

pub struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        // splitmix64
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

/// BIP-173: fewer than five spare bits, all zero.
fn padding_ok(words: &[u5]) -> bool {
    let spare = words.len() * 5 % 8;
    let last = words.last().map_or(0, |w| w.to_u8());
    spare < 5 && last & ((1 << spare) - 1) as u8 == 0
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let cases: usize = args[1].parse().unwrap();
    let mut rng = Rng(args[2].parse().unwrap());
    let mut out = String::new();
    let mut tally = std::collections::BTreeMap::<&str, usize>::new();

    for case in 0..cases {
        let hrp: String = (0..1 + rng.below(12))
            .map(|_| loop {
                let c = (33 + rng.below(94)) as u8 as char;
                if !c.is_ascii_uppercase() {
                    break c;
                }
            })
            .collect();
        let (min, max) = if case % 50 == 0 { (900, 400) } else { (0, 80) };
        let words: Vec<u5> = (0..min + rng.below(max))
            .map(|_| u5::try_from_u8(rng.below(32) as u8).unwrap())
            .collect();
        let mut words = words;
        if rng.below(4) != 0 {
            // Most cases get clean padding, so that accepts are common.
            while !padding_ok(&words) {
                words.pop();
                let n = words.len() * 5 % 8;
                if n < 5 {
                    if let Some(w) = words.last_mut() {
                        *w = u5::try_from_u8(w.to_u8() & !(((1u16 << n) - 1) as u8)).unwrap();
                    }
                }
            }
        }
        let variant = if rng.below(2) == 0 { Variant::Bech32 } else { Variant::Bech32m };
        let mut text = bech32::encode(&hrp, &words, variant).unwrap();
        match rng.below(6) {
            0 => text = text.to_ascii_uppercase(),
            1 | 2 => {
                let mut raw = text.into_bytes();
                for _ in 0..1 + rng.below(3) {
                    let at = rng.below(raw.len());
                    raw[at] = (32 + rng.below(95)) as u8;
                }
                text = String::from_utf8(raw).unwrap();
            }
            3 if rng.below(3) == 0 => text.truncate(rng.below(text.len())),
            _ => {}
        }

        let theirs = bech32_011::decode(&text);
        let words09 = bech32::decode(&text);
        let mut label = "-";
        let answer = match &theirs {
            Ok((hrp, data)) => {
                let (_, words, _) = words09.as_ref().expect("both versions accept");
                if !padding_ok(words) {
                    label = "padding";
                }
                format!("{}:{}", hrp.to_lowercase(), hex::encode(data))
            }
            Err(_) if text.len() > 1023 && words09.as_ref().is_ok_and(|(_, w, _)| padding_ok(w)) => {
                label = "length";
                let (hrp, words, _) = words09.as_ref().unwrap();
                let data = <Vec<u8> as bech32::FromBase32>::from_base32(words).unwrap();
                format!("{}:{}", hrp, hex::encode(data))
            }
            Err(_) => "err".to_string(),
        };
        *tally.entry(label).or_default() += 1;
        *tally.entry(if answer == "err" { "refused" } else { "answered" }).or_default() += 1;
        writeln!(out, "{text}\t{answer}\t{label}").unwrap();
    }
    std::fs::write(format!("{}/bech32_diff.tsv", args[3]), out).unwrap();

    let mut out = String::new();
    for case in 0..cases / 20 {
        let policy: Vec<u8> = (0..28).map(|_| rng.next() as u8).collect();
        let name: Vec<u8> = (0..case % 33).map(|_| rng.next() as u8).collect();
        let (policy, name) = (hex::encode(policy), hex::encode(name));
        let print = cip14::AssetFingerprint::from_parts(&policy, &name).unwrap();
        writeln!(out, "{policy}\t{name}\t{}", print.finger_print().unwrap()).unwrap();
    }
    std::fs::write(format!("{}/cip14_diff.tsv", args[3]), out).unwrap();
    eprintln!("{tally:?}");
}
