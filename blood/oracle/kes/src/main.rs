//! Writes `pkg/kes/vectors/pallas.txt` from Rust Pallas v1.5.2. Lines are
//!   key SCHEME DEPTH PERIOD PUBLIC-KEY BLAKE2B256(SECRET-KEY || PERIOD) SIGNATURE
//!   verify SCHEME DEPTH LABEL PERIOD PUBLIC-KEY MESSAGE SIGNATURE ok|ERROR-VARIANT
//! where an error while reading the signature counts as its verdict.
use pallas_crypto::hash::Hasher;
use pallas_crypto::kes::common::PublicKey;
use pallas_crypto::kes::errors::Error;
use pallas_crypto::kes::summed_kes::*;
use pallas_crypto::kes::traits::{KesCompactSig, KesSig, KesSk};

const SEED: [u8; 32] = *b"pallas in blood: kes oracle seed";
const MSG: &[u8] = b"kes oracle message";

fn name(r: Result<(), Error>) -> &'static str {
    match r {
        Ok(()) => "ok",
        Err(Error::Ed25519Signature(_)) => "Ed25519Signature",
        Err(Error::Ed25519InvalidCompressedFormat) => "Ed25519InvalidCompressedFormat",
        Err(Error::InvalidSecretKeySize(_)) => "InvalidSecretKeySize",
        Err(Error::InvalidPublicKeySize(_)) => "InvalidPublicKeySize",
        Err(Error::InvalidSignatureSize(_)) => "InvalidSignatureSize",
        Err(Error::InvalidSignatureCount(..)) => "InvalidSignatureCount",
        Err(Error::DataInZeroArea) => "DataInZeroArea",
        Err(Error::KeyCannotBeUpdatedMore) => "KeyCannotBeUpdatedMore",
        Err(Error::InvalidHashComparison) => "InvalidHashComparison",
    }
}

macro_rules! run {
    ($scheme:expr, $depth:expr, $sk:ident, $sig:ident) => {{
        let mut buf = [0u8; $sk::SIZE + 4];
        let mut seed = SEED;
        let (mut sk, pk): ($sk, PublicKey) = $sk::keygen(&mut buf, &mut seed);
        let total = 1u32 << $depth;
        let verify = |label: &str, period: u32, pk: &PublicKey, m: &[u8], sig: &[u8]| {
            let verdict = name($sig::from_bytes(sig).and_then(|s| s.verify(period, pk, m)));
            let sig = if sig.is_empty() { "-".into() } else { hex::encode(sig) };
            println!(
                "verify {} {} {label} {period} {} {} {sig} {verdict}",
                $scheme, $depth, hex::encode(pk.as_bytes()), hex::encode(m)
            );
        };
        for period in 0..total {
            let sig = sk.sign(MSG);
            sig.verify(period, &pk, MSG).unwrap();
            let bytes = sig.to_bytes();
            if [0, 1, total / 2 - 1, total / 2, total - 1].contains(&period) {
                println!(
                    "key {} {} {} {} {} {}",
                    $scheme, $depth, period,
                    hex::encode(pk.as_bytes()),
                    hex::encode(Hasher::<256>::hash(sk.as_bytes())),
                    hex::encode(bytes)
                );
            }
            if period == total / 2 {
                for p in 0..total.min(16) {
                    verify("period", p, &pk, MSG, &bytes);
                }
                verify("message", period, &pk, b"another message", &bytes);
                let other = PublicKey::from_bytes(&[7; 32]).unwrap();
                verify("public-key", period, &other, MSG, &bytes);
                // One flipped bit in every field, first and last byte.
                for at in (0..bytes.len()).filter(|i| i % 32 == 0 || i % 32 == 31) {
                    let mut bad = bytes;
                    bad[at] ^= 1;
                    verify(&format!("flip-{at}"), period, &pk, MSG, &bad);
                }
                for cut in [0, 1, 63, 64, 96, bytes.len() - 32, bytes.len() - 1] {
                    verify("truncated", period, &pk, MSG, &bytes[..cut]);
                }
                let mut long = bytes.to_vec();
                long.push(0);
                verify("extended", period, &pk, MSG, &long);
            }
            if period + 1 < total {
                sk.update().unwrap();
            } else {
                assert_eq!(sk.update(), Err(Error::KeyCannotBeUpdatedMore));
                for p in [total - 1, total, total + 1, 2 * total, u32::MAX] {
                    verify("past-the-end", p, &pk, MSG, &bytes);
                }
            }
        }
    }};
}

fn main() {
    run!("sum", 1, Sum1Kes, Sum1KesSig);
    run!("sum", 2, Sum2Kes, Sum2KesSig);
    run!("sum", 3, Sum3Kes, Sum3KesSig);
    run!("sum", 4, Sum4Kes, Sum4KesSig);
    run!("sum", 5, Sum5Kes, Sum5KesSig);
    run!("sum", 6, Sum6Kes, Sum6KesSig);
    run!("sum", 7, Sum7Kes, Sum7KesSig);
    run!("compact", 1, Sum1CompactKes, Sum1CompactKesSig);
    run!("compact", 2, Sum2CompactKes, Sum2CompactKesSig);
    run!("compact", 3, Sum3CompactKes, Sum3CompactKesSig);
    run!("compact", 4, Sum4CompactKes, Sum4CompactKesSig);
    run!("compact", 5, Sum5CompactKes, Sum5CompactKesSig);
    run!("compact", 6, Sum6CompactKes, Sum6CompactKesSig);
    run!("compact", 7, Sum7CompactKes, Sum7CompactKesSig);
}
