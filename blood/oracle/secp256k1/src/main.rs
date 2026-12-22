//! Writes `pkg/secp256k1/vectors/*.txt`: `<ecdsa|schnorr> <key> <message> <signature> <outcome>`,
//! hex fields, `-` when empty. The outcome comes from libsecp256k1 called the way
//! cardano-base does, and must agree with the verdict each source file carries.
//!
//! cargo run -- <plutus>/plutus-conformance/test-cases/uplc/evaluation/builtin/semantics \
//!     <bip-0340/test-vectors.csv> <wycheproof/testvectors_v1> <out dir>

use secp256k1::{ecdsa, schnorr, All, Message, PublicKey, Secp256k1, SecretKey, XOnlyPublicKey};
use sha2::{Digest, Sha256};
use std::{fs, path::Path};

const N: &str = "fffffffffffffffffffffffffffffffebaaedce6af48a03bbfd25e8cd0364141";

/// cardano-base `EcdsaSecp256k1.hs` and `SchnorrSecp256k1.hs`, plutus `Crypto/Secp256k1.hs`.
fn outcome(c: &Secp256k1<All>, alg: &str, key: &[u8], msg: &[u8], sig: &[u8]) -> &'static str {
    let ok = if alg == "ecdsa" {
        // secp256k1_ec_pubkey_parse also takes 65 bytes; the Haskell type fixes 33.
        let key = match PublicKey::from_slice(key) {
            Ok(k) if key.len() == 33 => k,
            _ => return "PublicKey",
        };
        let Ok(sig) = ecdsa::Signature::from_compact(sig) else { return "Signature" };
        let Ok(msg) = Message::from_digest_slice(msg) else { return "MessageHash" };
        c.verify_ecdsa(&msg, &sig, &key).is_ok()
    } else {
        let Ok(key) = XOnlyPublicKey::from_slice(key) else { return "PublicKey" };
        let Ok(sig) = schnorr::Signature::from_slice(sig) else { return "Signature" };
        c.verify_schnorr(&sig, msg, &key).is_ok()
    };
    if ok { "true" } else { "false" }
}

struct Out(Vec<String>);

impl Out {
    fn push(&mut self, c: &Secp256k1<All>, alg: &str, k: &[u8], m: &[u8], s: &[u8]) -> &'static str {
        let o = outcome(c, alg, k, m, s);
        let h = |b: &[u8]| if b.is_empty() { "-".into() } else { hex::encode(b) };
        self.0.push(format!("{alg} {} {} {} {o}\n", h(k), h(m), h(s)));
        o
    }
    fn save(self, dir: &str, name: &str) {
        println!("{name}: {}", self.0.len());
        fs::write(Path::new(dir).join(name), self.0.concat()).unwrap();
    }
}

fn is_error(o: &str) -> bool { o != "true" && o != "false" }

/// Deterministic bytes.
struct Rng(u64);
impl Rng {
    fn b32(&mut self) -> [u8; 32] {
        self.0 += 1;
        Sha256::digest(self.0.to_be_bytes()).into()
    }
    fn below(&mut self, n: usize) -> usize {
        u64::from_be_bytes(self.b32()[..8].try_into().unwrap()) as usize % n
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (uplc, bip, wyche, out) = (&a[1], &a[2], &a[3], &a[4]);
    let c = Secp256k1::new();

    let mut v = Out(vec![]);
    for (alg, dir) in [("ecdsa", "verifyEcdsaSecp256k1Signature"), ("schnorr", "verifySchnorrSecp256k1Signature")] {
        let mut cases: Vec<_> = fs::read_dir(Path::new(uplc).join(dir)).unwrap()
            .map(|e| e.unwrap().path()).filter(|p| p.is_dir()).collect();
        cases.sort();
        for p in cases {
            let name = p.file_name().unwrap().to_str().unwrap();
            let src = fs::read_to_string(p.join(format!("{name}.uplc"))).unwrap();
            let want = fs::read_to_string(p.join(format!("{name}.uplc.expected"))).unwrap();
            // Drop comments, then take the three byte strings in order.
            let src: String = src.lines().map(|l| l.split("--").next().unwrap()).collect::<Vec<_>>().join("\n");
            let mut f: Vec<Vec<u8>> = src.split('#').skip(1)
                .map(|t| hex::decode(t.chars().take_while(|c| c.is_ascii_hexdigit()).collect::<String>()).unwrap())
                .collect();
            assert_eq!(f.len(), 3, "{name}");
            if src.contains("sha2_256") { f[1] = Sha256::digest(&f[1]).to_vec() }
            if src.contains("sha3_256") { f[1] = sha3::Sha3_256::digest(&f[1]).to_vec() }
            let got = v.push(&c, alg, &f[0], &f[1], &f[2]);
            let agree = if want.contains("evaluation failure") { is_error(got) }
                else { want.contains("True") == (got == "true") && !is_error(got) };
            assert!(agree, "{dir}/{name}: {got}");
        }
    }
    v.save(out, "conformance.txt");

    let mut v = Out(vec![]);
    for line in fs::read_to_string(bip).unwrap().lines().skip(1) {
        let f: Vec<&str> = line.split(',').collect();
        let h = |i: usize| hex::decode(f[i]).unwrap();
        let got = v.push(&c, "schnorr", &h(2), &h(4), &h(5));
        assert_eq!(got == "true", f[6] == "TRUE", "{line}");
    }
    v.save(out, "bip340.txt");

    // Raw r || s signatures; then DER ones under Bitcoin's low-s rule, which is also ours.
    let mut v = Out(vec![]);
    for (file, der) in [("ecdsa_secp256k1_sha256_p1363_test.json", false), ("ecdsa_secp256k1_sha256_bitcoin_test.json", true)] {
        let j: serde_json::Value = serde_json::from_slice(&fs::read(Path::new(wyche).join(file)).unwrap()).unwrap();
        for g in j["testGroups"].as_array().unwrap() {
            let full = hex::decode(g["publicKey"]["uncompressed"].as_str().unwrap()).unwrap();
            let mut key = vec![2 + (full[64] & 1)];
            key.extend(&full[1..33]);
            for t in g["tests"].as_array().unwrap() {
                let h = |k: &str| hex::decode(t[k].as_str().unwrap()).unwrap();
                let (msg, mut sig) = (Sha256::digest(h("msg")), h("sig"));
                if der {
                    let Ok(s) = ecdsa::Signature::from_der(&sig) else {
                        assert_eq!(t["result"], "invalid");
                        continue;
                    };
                    sig = s.serialize_compact().to_vec();
                }
                let got = v.push(&c, "ecdsa", &key, &msg, &sig);
                let valid = t["result"] == "valid";
                if valid != (got == "true") {
                    // p1363 has no low-s rule: only a high s may separate the verdicts.
                    let mut low = ecdsa::Signature::from_compact(&sig).unwrap();
                    low.normalize_s();
                    assert!(valid && !der && low.serialize_compact()[..] != sig[..], "{t}");
                }
            }
        }
    }
    v.save(out, "wycheproof.txt");

    let mut v = Out(vec![]);
    let mut rng = Rng(0);
    let n = hex::decode(N).unwrap();
    for i in 0..300usize {
        let ecdsa = i % 2 == 0;
        // Small keys too: they make the two halves of the double multiplication collide.
        let mut sk = rng.b32();
        if i % 5 == 0 { sk = [0; 32]; sk[31] = 1 + (i % 17) as u8 }
        let sk = SecretKey::from_slice(&sk).unwrap();
        let len = if ecdsa { 32 } else { rng.below(200) };
        let mut msg: Vec<u8> = (0..7).flat_map(|_| rng.b32()).take(len).collect();
        if ecdsa && i % 14 == 0 { msg = vec![if i % 28 == 0 { 0 } else { 0xff }; 32] }
        let (mut key, mut sig) = if ecdsa {
            let m = Message::from_digest_slice(&msg).unwrap();
            (sk.public_key(&c).serialize().to_vec(), c.sign_ecdsa(&m, &sk).serialize_compact().to_vec())
        } else {
            let kp = sk.keypair(&c);
            // The crate only signs 32 bytes through its safe API in this version; the
            // verifier takes any length, so sign with the raw binding.
            let mut s = [0u8; 64];
            let aux = rng.b32();
            let r = unsafe {
                let p = secp256k1::ffi::SchnorrSigExtraParams::new(None, aux.as_ptr() as *const _);
                secp256k1::ffi::secp256k1_schnorrsig_sign_custom(
                    c.ctx().as_ptr(), s.as_mut_ptr(), msg.as_ptr(), msg.len(),
                    secp256k1::ffi::CPtr::as_c_ptr(&kp) as *const _, &p)
            };
            assert_eq!(r, 1);
            (kp.x_only_public_key().0.serialize().to_vec(), s.to_vec())
        };
        let alg = if ecdsa { "ecdsa" } else { "schnorr" };
        assert_eq!(v.push(&c, alg, &key, &msg, &sig), "true");
        match rng.below(9) {
            0 => { let b = rng.below(512); sig[b / 8] ^= 1 << (b % 8) }
            1 => { let b = rng.below(key.len() * 8); key[b / 8] ^= 1 << (b % 8) }
            2 if !msg.is_empty() => { let b = rng.below(msg.len() * 8); msg[b / 8] ^= 1 << (b % 8) }
            // n - s
            3 => {
                let s = SecretKey::from_slice(&sig[32..]).unwrap().negate();
                sig[32..].copy_from_slice(&s.secret_bytes());
            }
            4 => { let at = 32 * rng.below(2); sig[at..at + 32].copy_from_slice(&n); sig[at + 31] -= rng.below(3) as u8 }
            5 => { let at = 32 * rng.below(2); sig[at..at + 32].fill(0); sig[at + 31] = rng.below(2) as u8 }
            6 => { let l = rng.below(sig.len()); sig.truncate(l) }
            7 => { if rng.below(2) == 0 { key.pop(); } else { key.push(0) } }
            _ => { let at = 32 * rng.below(2); sig[at..at + 32].fill(0xff) }
        }
        v.push(&c, alg, &key, &msg, &sig);
    }
    v.save(out, "random.txt");
}
